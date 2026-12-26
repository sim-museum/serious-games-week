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

#[cfg(test)]
mod tests {
    use super::*;
    use vu_sim::dict;

    #[test]
    fn the_list_is_the_bundles_throws_by_trigger_box_and_the_8_fakes() {
        tb::set_udbh_on(false);
        let e = entries();
        let rows: std::collections::BTreeSet<&str> = e.iter().filter(|e| !e.fake).map(|e| e.row.as_str()).collect();
        assert_eq!(rows.len(), 27, "the bundle's gamepad rows, the upside-down backhand off");
        let bands = e.iter().filter(|e| e.bin.is_some()).count();
        assert_eq!(bands, 22 * 4, "22 rows a trigger sweeps, four boxes each");
        assert_eq!(e.iter().filter(|e| !e.fake).count(), 93, "88 boxes and 5 rows with no trigger");
        assert_eq!(e.len(), 101, "N with the upside-down backhand off");
        assert!(e.iter().all(|e| !e.name.contains('?') && !e.pad.is_empty() && !e.keys.is_empty()), "every entry has its name and both commands");
        let ids: std::collections::HashSet<&str> = e.iter().map(|e| e.id.as_str()).collect();
        assert_eq!(ids.len(), e.len(), "no entry twice");
        tb::set_udbh_on(true);
        assert_eq!(entries().len(), 105, "N with the upside-down backhand on: its four boxes");
        tb::set_udbh_on(false);
        assert_eq!(makeable(true).len(), 43, "the Simple gamepad: 35 throws and the 8 fakes");
        assert_eq!(round_size(true), ROUND);
        assert_eq!(round_size(false), ROUND);
    }

    #[test]
    fn each_bundle_row_and_box_thrown_is_its_own_entry() {
        tb::set_udbh_on(true);
        for r in tb::rows().items() {
            let r = r.dict();
            if !tb::made_with(&r, "pad") {
                continue;
            }
            let id = r.at("id").s().to_string();
            let ss: Vec<f64> = if tb::is_band(&r) { vec![0.2, 0.3, 0.45, 0.55, 0.7, 0.8, 0.95] } else { vec![0.0] };
            for s in ss {
                let ko = tb::opts_for(&r, s, "backhand", 15.0);
                let (kind, o) = (ko.at(0).s(), ko.at(1).dict());
                let row = row_of_throw(&kind, &o);
                assert_eq!(row.as_deref(), Some(id.as_str()), "row {id} at {s}: {:?}", ko);
                let [lt, rt] = tb::triggers(&r, s);
                let mut v = Variety::default();
                v.feel(lt, rt);
                let want = entry_id(&id, tb::is_band(&r).then(|| tb::slice_of(&r, s) as usize));
                assert_eq!(v.entry_for(&id, s_of_throw(&id, &kind, &o), lt, rt), want, "row {id} at {s}");
            }
        }
        tb::set_udbh_on(false);
    }

    #[test]
    fn a_trigger_box_holds_at_its_edge() {
        let mut b = Bin::default();
        for (v, want) in [(0.2, 0), (0.26, 0), (0.27, 0), (0.29, 1), (0.24, 1), (0.23, 1), (0.21, 0), (0.6, 2), (0.49, 2), (0.46, 1), (1.0, 3), (0.74, 3), (0.71, 2)] {
            b.feel(v);
            assert_eq!(b.b, want, "at {v}");
        }
        let mut b = Bin::default();
        b.feel(0.51);
        b.feel(0.6);
        for k in 0..40 {
            b.feel(0.5 + if k % 2 == 0 { 0.015 } else { -0.015 });
            assert_eq!(b.b, 2, "no flicker");
        }
        let mut b = Bin::default();
        for (i, l) in vu_sim::key_throw::LEVELS.iter().enumerate().rev() {
            b.feel(*l);
            assert_eq!(b.b, i);
        }
    }

    #[test]
    fn the_same_row_in_another_box_is_another_throw() {
        let mut v = Variety { on: true, ..Default::default() };
        v.feel(0.0, 0.6);
        let a = v.entry_for("bh_more", Some(0.6), 0.0, 0.6);
        assert_eq!(a, "bh_more@2");
        v.made(&a);
        v.feel(0.0, 0.9);
        let b = v.entry_for("bh_more", Some(0.9), 0.0, 0.9);
        assert_eq!(b, "bh_more@3");
        assert!(!v.is_used(&b), "another box: still to make");
        v.feel(0.0, 0.62);
        assert!(v.is_used(&v.entry_for("bh_more", Some(0.62), 0.0, 0.62)), "the same box again: made");
        assert_eq!(v.entry_for("floater", s_of_throw("floater", "backhand", &dict! {"floaty" => 0.85}), 0.0, 0.0), "floater@2");
        assert_eq!(v.entry_for("bh_high", Some(1.0), 0.0, 0.0), "bh_high@3");
    }

    #[test]
    fn the_dump_the_huck_and_simples_throw_count_as_the_throw_they_are() {
        assert_eq!(row_of_throw("backhand", &dict! {"floaty" => 0.85}).as_deref(), Some("floater"), "a dump behind: floaty");
        assert_eq!(row_of_throw("cloud", &dict! {}).as_deref(), Some("floater"));
        assert_eq!(s_of_throw("floater", "cloud", &dict! {}), Some(1.0), "the cloud: the floater's top box");
        assert_eq!(row_of_throw("forehand", &dict! {"huck" => true, "no_force" => true}).as_deref(), Some("fh"), "Simple's huck");
        assert_eq!(row_of_throw("backhand", &dict! {"high" => 1.0}).as_deref(), Some("bh_high"), "Simple's A on a break");
        assert_eq!(row_of_throw("low_forehand", &dict! {}).as_deref(), Some("fh_low"));
        assert_eq!(row_of_throw("high_backhand", &dict! {}).as_deref(), Some("bh_high"), "the mouse's H");
        assert_eq!(row_of_throw("backhand", &dict! {"io" => true}).as_deref(), Some("bh_anhyzer"), "the mouse's bent back");
        assert_eq!(row_of_throw("push", &dict! {}), None, "outside the list");
        assert_eq!(s_of_throw("bh_lt", "backhand", &dict! {"touch" => true}), None, "a touch: the trigger's own box");
        assert_eq!(entry_of_fake(Some("hammer"), true), "fake_hammer", "never low");
        assert_eq!(entry_of_fake(None, true), "lowfake_pivot");
    }

    #[test]
    fn a_repeat_is_refused_and_the_round_resets_at_20() {
        let mut v = Variety { on: true, ..Default::default() };
        let list = makeable(false);
        v.made(&list[0].id);
        assert!(v.is_used(&list[0].id));
        v.made(&list[0].id);
        assert_eq!(v.used.len(), 1, "made again: still one entry");
        for e in list.iter().skip(1).take(18) {
            v.made(&e.id);
        }
        assert_eq!(v.used.len(), 19, "19 different");
        assert!(v.is_used(&list[0].id), "the first throw is still out after 18 others");
        v.made(&list[19].id);
        assert!(v.used.is_empty(), "20 different: the list starts again");
        assert_eq!(v.rounds, 1);
        assert_eq!(v.say, SAY_ROUND);
        assert!(!v.is_used(&list[0].id), "the first throw is back");
    }

    #[test]
    fn the_keyboards_list_is_its_throws_once_each() {
        tb::set_udbh_on(false);
        let k = entries_for(true);
        assert_eq!(k.len(), 43, "N_kb: the 27 throws the arrows and the number pad make, once each, the keyboard's 8 own throws and the 8 fakes");
        assert!(KEY_ONLY.iter().all(|(id, _, _)| k.iter().any(|e| &e.id == id)) && !entries().iter().any(|e| e.row.starts_with("k_")), "the keyboard's own throws: its list only");
        assert!(k.iter().all(|e| e.bin.is_none()), "no trigger boxes");
        tb::set_udbh_on(true);
        assert_eq!(entries_for(true).len(), 44, "N_kb with the upside-down backhand");
        tb::set_udbh_on(false);
        let mut v = Variety { on: true, keyboard: true, ..Default::default() };
        v.feel(0.0, 0.45);
        assert_eq!(v.entry_for("bh_more", Some(0.45), 0.0, 0.45), "bh_more");
        v.made("bh_more");
        v.feel(0.0, 1.0);
        assert!(v.is_used(&v.entry_for("bh_more", Some(1.0), 0.0, 1.0)), "another level: the same throw");
        v.made("bh");
        v.made("fake_pivot");
        assert_eq!(v.made_count(), 3);
        v.keyboard = false;
        assert_eq!(v.made_count(), 2, "the backhand and the pivot fake carry over; the gamepad's fast backhand is four boxes");
        assert!(v.is_used("bh") && !v.is_used("bh_more@3"));
        assert_eq!(panel_text(&v, &[], false, false)[1], "LT #...   RT ...#", "the gamepad's gauges");
        v.keyboard = true;
        assert!(!panel_text(&v, &[], true, false)[1].starts_with("LT"), "the keyboard: no gauges");
    }

    #[test]
    fn the_upside_down_backhand_switched_off_stops_counting() {
        tb::set_udbh_on(true);
        let mut v = Variety { on: true, ..Default::default() };
        v.made("udbh@1");
        v.made("bh");
        assert_eq!(v.made_count(), 2);
        tb::set_udbh_on(false);
        assert_eq!(v.made_count(), 1, "off: its entry is no longer on the list");
        assert!(!entries().iter().any(|e| e.row == "udbh"));
        for e in makeable(false).iter().filter(|e| e.id != "bh").take(18) {
            v.made(&e.id);
        }
        assert_eq!(v.made_count(), 19, "the round still needs 20 on the list");
        v.made("fake_pivot");
        assert!(v.used.is_empty() && v.rounds == 1, "20 different on the list: reset");
    }

    #[test]
    fn fakes_count_and_a_used_fake_is_refused() {
        crate::args::init(true);
        let mut m = crate::sim::build_sim(1).m;
        let mut v = Variety { on: true, ..Default::default() };
        let Gate::Go(Some(id)) = gate_fake(&mut v, &mut m, Some("forehand"), true) else { panic!("a first fake goes") };
        assert_eq!(id, "lowfake_fh");
        v.made(&id);
        let p = m.teams[0][0];
        m.take_(Some(p));
        m.phase = Phase::HOLD;
        m.windup_left = 0.0;
        m.faking = 0.0;
        assert!(matches!(gate_fake(&mut v, &mut m, Some("forehand"), true), Gate::Refused));
        assert_eq!(v.say, SAY_USED);
        assert!(matches!(gate_fake(&mut v, &mut m, Some("forehand"), false), Gate::Go(Some(_))), "the high one is another fake");
        v.on = false;
        assert!(matches!(gate_fake(&mut v, &mut m, Some("forehand"), true), Gate::Go(None)), "off: nothing refused or counted");
    }

    #[test]
    fn two_players_keep_their_own_rounds() {
        let mut a = Variety { on: true, ..Default::default() };
        let mut b = Variety { on: true, ..Default::default() };
        a.made("bh");
        assert!(a.is_used("bh") && !b.is_used("bh"));
        b.made("hammer");
        assert!(!a.is_used("hammer"));
    }

    #[test]
    fn a_new_match_starts_the_round_again_points_do_not() {
        crate::args::init(true);
        let m = crate::sim::build_sim(1).m;
        let mut v = Variety { on: true, ..Default::default() };
        v.sync(&m, 0.0, false, false, 0.0, 0.0);
        v.made("bh");
        let mut m2 = m;
        m2.clock += 30.0;
        m2.score = vec![1, 0];
        v.sync(&m2, 0.0, false, false, 0.0, 0.0);
        assert!(v.is_used("bh"), "a point later, the same match: kept");
        let fresh = crate::sim::build_sim(1).m;
        v.sync(&fresh, 0.0, false, false, 0.0, 0.0);
        assert!(v.used.is_empty(), "a new match: the round starts again");
        v.made("fh");
        let mut p = fresh;
        p.practice = "throw".into();
        v.sync(&p, 0.0, false, false, 0.0, 0.0);
        assert!(v.used.is_empty(), "a practice: its own session");
    }

    #[test]
    fn the_panel_says_the_count_the_gauges_and_marks_each_box() {
        let mut v = Variety { on: true, ..Default::default() };
        let t0 = panel_text(&v, &[], false, false);
        assert_eq!(t0[0], "VARIETY THROW CHALLENGE   made 0 of 20");
        assert_eq!(t0[1], "LT #...   RT #...");
        assert_eq!(t0.iter().filter(|l| l.starts_with('[')).count(), 35, "a line for each of the 27 rows and the 8 fakes");
        assert!(t0.contains(&"[....] Backhand, fast".to_string()) && t0.contains(&"[.] Backhand".to_string()));
        v.made("bh_more@0");
        v.made("bh_more@3");
        v.feel(0.0, 0.6);
        let next = vec!["bh_more@2".to_string()];
        let t = panel_text(&v, &next, false, false);
        assert_eq!(t[1], "LT #...   RT ..#.");
        assert!(t.contains(&"[x.>x] Backhand, fast".to_string()), "{t:?}");
        assert_eq!(t.last().unwrap(), "Backhand, fast  ·  trigger box 3 of 4: RT (sweep) + D-pad ◀");
        v.made("bh_more@2");
        let t = panel_text(&v, &next, false, false);
        assert_eq!(t.last().unwrap(), "Backhand, fast  ·  trigger box 3 of 4: made already; boxes 2 still to make");
        assert!(panel_text(&v, &next, true, false).contains(&"[xxxx] Backhand, fast".to_string()) == false);
        for e in makeable(false).iter().filter(|e| !e.id.starts_with("bh_more")).take(4) {
            v.made(&e.id);
        }
        assert_eq!(panel_text(&v, &[], false, false)[0], "VARIETY THROW CHALLENGE   made 7 of 20");
        assert_eq!(panel_text(&v, &["fh".into()], true, false).last().unwrap(), "Forehand: hold →", "the keyboard player's command");
        for e in makeable(false) {
            if v.rounds > 0 {
                break;
            }
            v.made(&e.id);
        }
        let t20 = panel_text(&v, &[], false, false);
        assert_eq!(t20[0], "VARIETY THROW CHALLENGE   made 0 of 20", "20 made: the list again");
        assert_eq!(t20[2], SAY_ROUND);
        v.refuse();
        assert_eq!(panel_text(&v, &[], false, false)[2], SAY_USED);
        let mut s = Variety { on: true, simple_pad: true, ..Default::default() };
        s.made("fake_pivot");
        assert_eq!(panel_text(&s, &["fake_pivot".into()], false, true).last().unwrap(), "Pivot fake: made already this round");
    }

    #[test]
    fn the_panel_fits_and_keeps_off_the_huds_boxes() {
        tb::set_udbh_on(true);
        let list = makeable(false);
        let s = panel_size(&list);
        let sk = panel_size(&entries_for(true));
        tb::set_udbh_on(false);
        assert!(sk.x < 600.0 && sk.y <= s.y, "the keyboard's three columns: {sk:?}");
        for screen in [Vec2::new(1600.0, 1000.0), Vec2::new(1600.0, 900.0), crate::canvas::MIN_LAYOUT] {
            let keep = [
                Rect::from_corners(Vec2::new(16.0, 10.0), Vec2::new(560.0, 48.0)),
                Rect::from_corners(Vec2::new(16.0, screen.y - 30.0 - 459.0f32.min(screen.y - 200.0) - 4.0), Vec2::new(194.0, screen.y - 26.0)),
                Rect::from_corners(Vec2::new(screen.x - 145.0, 156.0), Vec2::new(screen.x - 45.0, 264.0)),
                Rect::from_corners(Vec2::new(screen.x - 295.0, screen.y - 460.0), Vec2::new(screen.x - 115.0, screen.y - 260.0)),
            ];
            let at = crate::canvas::place_off(&keep, screen, Vec2::new(16.0, 58.0), s).expect("a place for the panel");
            let r = Rect::from_corners(at, at + s);
            assert!(keep.iter().all(|k| k.intersect(r).is_empty()), "{screen:?}: {r:?}");
            assert!(r.max.x <= screen.x && r.max.y <= screen.y);
        }
        assert!(s.x < 460.0 && s.y < 370.0, "compact: {s:?}");
    }
}
