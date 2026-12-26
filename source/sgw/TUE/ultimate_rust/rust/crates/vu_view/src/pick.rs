// SPDX-License-Identifier: MPL-2.0

use crate::canvas::{Align, Canvas, CanvasSet};
use crate::input::{Human, RawEv};
use crate::bindings::PadEvent;
use crate::pad::Gamepad;
use crate::sim::Sim;
use bevy::prelude::*;
use vu_gd::{Vec2 as GV2, Vec3 as GV3};
use vu_sim::match_::consts::{Phase, TWO_PRACTICES};
use vu_sim::match_::Match;
use vu_sim::var::{Arr, Dict, Var};

const PLAYERS: i64 = 7;
const CHOOSING: &str = "still choosing";
const PICK_COLS: [(f32, f32, f32); 8] = [
    (1.0, 0.85, 0.2),
    (0.3, 0.85, 1.0),
    (1.0, 0.45, 0.75),
    (0.55, 1.0, 0.4),
    (1.0, 0.6, 0.25),
    (0.75, 0.6, 1.0),
    (0.95, 0.95, 0.95),
    (0.4, 1.0, 0.85),
];
const LOCAL_GROUPS: [&[&[&str]]; 5] = [
    &[&["pad1", "keys"], &["pad2"]],
    &[&["pad1"], &["pad2"], &["keys"]],
    &[&["pad1"], &["pad2", "keys"]],
    &[&["pad1", "pad2"], &["keys"]],
    &[&["pad1", "pad2", "keys"]],
];

#[derive(Clone, Debug, PartialEq)]
pub struct Entry {
    pub team: i64,
    pub slot: i64,
    pub line: &'static str,
}

#[derive(Clone, Debug, Default)]
pub struct PickHuman {
    pub src: &'static str,
    pub name: String,
    pub lead: &'static str,
    pub pick: Option<Entry>,
    pub ring: Option<Entry>,
    pub seat: i64,
    pub flick: bool,
    pub col: Color,
    pub team: Option<i64>,
    pub colour: String,
}

impl PickHuman {
    pub fn follower(&self) -> bool {
        self.lead != self.src
    }
}

#[derive(Default)]
pub struct Pick {
    pub on: bool,
    pub pending: bool,
    pub humans: Vec<PickHuman>,
    pub note: String,
    pub practice: String,
    huddle: bool,
    pub cam_due: bool,
    pub hosting: bool,
    pub local: bool,
    test: Option<String>,
    test_done: bool,
    auto: bool,
    auto_at: Option<u64>,
    group_active: Vec<(&'static str, &'static str)>,
}

impl Pick {
    pub fn from_env() -> Pick {
        let test = std::env::var("VU_PICK_TEST").ok().filter(|v| !v.is_empty());
        Pick { hosting: test.is_some(), auto: std::env::var("VU_PICK_AUTO").is_ok(), test, ..Default::default() }
    }
    pub fn wanted(&self) -> bool {
        self.hosting || self.local || self.test.is_some()
    }
    fn human(&self, src: &str) -> Option<usize> {
        self.humans.iter().position(|h| h.src == src)
    }
    fn lead_of(&self, i: usize) -> usize {
        self.human(self.humans[i].lead).unwrap_or(i)
    }
    pub fn leads(&self) -> usize {
        self.humans.iter().filter(|h| !h.follower()).count()
    }
    pub fn gp_index(&self, i: usize) -> Option<usize> {
        if let Some((s, d)) = self.humans.get(i).and_then(|h| net_pad_of(h.src)) {
            return Some(if d == 0 { s as usize } else { 8 + s as usize });
        }
        let i = self.lead_of(i);
        (i < 2).then_some(i)
    }
}

pub fn net_src(seat: i8) -> &'static str {
    const N: [&str; 8] = ["", "net1", "net2", "net3", "net4", "net5", "net6", "net7"];
    if (1..8).contains(&seat) { N[seat as usize] } else { "" }
}

pub fn net_src2(seat: i8) -> &'static str {
    const N: [&str; 8] = ["", "net1:p1", "net2:p1", "net3:p1", "net4:p1", "net5:p1", "net6:p1", "net7:p1"];
    if (1..8).contains(&seat) { N[seat as usize] } else { "" }
}

pub fn net_src_d(seat: i8, d: usize) -> &'static str {
    if d == 0 { net_src(seat) } else { net_src2(seat) }
}

pub fn net_seat_of(src: &str) -> Option<i8> {
    net_pad_of(src).map(|(s, _)| s)
}

pub fn net_pad_of(src: &str) -> Option<(i8, usize)> {
    let r = src.strip_prefix("net")?;
    let (n, d) = match r.split_once(":p") {
        Some((n, "1")) => (n, 1),
        Some(_) => return None,
        None => (r, 0),
    };
    n.parse::<i8>().ok().filter(|s| (1..8).contains(s)).map(|s| (s, d))
}

fn col(i: usize) -> Color {
    let c = PICK_COLS[i % PICK_COLS.len()];
    Color::srgb(c.0, c.1, c.2)
}

pub fn player_colour(key: &str) -> Option<Color> {
    iq_sgwplay::seats::colour_rgb(key).map(|(r, g, b)| Color::srgb_u8(r, g, b))
}

fn colour_or(key: &str, i: usize) -> Color {
    player_colour(key).unwrap_or_else(|| col(i))
}

pub fn feet_marks(h: &Human, m: &mut Match) -> Vec<(usize, (u8, u8, u8))> {
    let mut who: Vec<(Option<(u8, u8, u8)>, Option<usize>)> = vec![];
    let leads: Vec<(usize, &PickHuman)> = h.pick.humans.iter().enumerate().filter(|(_, ph)| !ph.follower()).collect();
    let pad_team = |gp: Option<usize>, m: &Match| match gp {
        Some(0) => h.pad.team_of(m),
        Some(1) => h.pad2.team_of(m),
        _ => -1,
    };
    for (n, &(i, ph)) in leads.iter().enumerate() {
        let mut asked = iq_sgwplay::seats::colour_rgb(&ph.colour);
        if asked.is_none() && n == 0 && net_seat_of(ph.src).is_none() {
            asked = crate::control_ring::remembered_colour().and_then(|c| iq_sgwplay::seats::colour_rgb(&c));
        }
        let p = if h.pick.on {
            ph.pick.as_ref().and_then(|e| m.teams.get(e.team.clamp(0, 1) as usize).and_then(|t| t.get(e.slot.clamp(0, 6) as usize)).copied())
        } else if m.multi() {
            (ph.seat >= 0 && ph.seat < m.seats.len() as i64).then(|| m.seat_player(ph.seat)).flatten()
        } else {
            let t = pad_team(h.pick.gp_index(i), m);
            crate::control_ring::controlled(m, t)
        };
        who.push((asked, p));
    }
    if leads.is_empty() && !h.pick.on && !m.multi() {
        let first = h.plan_colour_of_src("pad1").or_else(crate::control_ring::remembered_colour);
        who.push((first.and_then(|c| iq_sgwplay::seats::colour_rgb(&c)), crate::control_ring::controlled(m, h.pad.team_of(m))));
        if m.two_players() {
            let second = h.plan_colour_of_src("pad2").and_then(|c| iq_sgwplay::seats::colour_rgb(&c));
            who.push((second, crate::control_ring::controlled(m, h.pad2.team_of(m))));
        }
    }
    let colours = crate::control_ring::resolve(&who.iter().map(|w| w.0).collect::<Vec<_>>());
    let mut out: Vec<(usize, (u8, u8, u8))> = vec![];
    for ((_, p), rgb) in who.into_iter().zip(colours) {
        if let Some(p) = p.filter(|&p| p < m.pl.len() && !m.pl[p].benched) {
            if !out.iter().any(|o| o.0 == p) {
                out.push((p, rgb));
            }
        }
    }
    out
}

fn e_dict(e: &Entry) -> Var {
    let d = Dict::new();
    d.set("team", e.team);
    d.set("slot", e.slot);
    d.set("line", e.line);
    Var::Dict(d)
}

fn same(a: &Option<Entry>, b: &Option<Entry>) -> bool {
    matches!((a, b), (Some(a), Some(b)) if a == b)
}

fn mode(m: &Match) -> &'static str {
    if m.pickup {
        "pickup"
    } else if m.practice.is_empty() {
        "match"
    } else {
        "practice"
    }
}

pub(crate) fn pickables(m: &Match) -> Vec<Entry> {
    let md = mode(m);
    let mut out = vec![];
    for t in 0..2usize {
        for i in 0..PLAYERS as usize {
            if m.pl[m.teams[t][i]].benched {
                continue;
            }
            out.push(Entry { team: t as i64, slot: i as i64, line: if md == "match" { "o" } else { "both" } });
        }
    }
    if md == "match" {
        for k in 0..2 * PLAYERS {
            out.push(Entry { team: k / PLAYERS, slot: k % PLAYERS, line: "d" });
        }
    }
    out
}

pub fn pos(m: &Match, e: &Entry) -> GV3 {
    if e.line == "d" && mode(m) == "match" {
        let s = crate::cues::bench_spot(e.team, e.slot as usize);
        return GV3::new(s.x as f64, 0.0, s.z as f64);
    }
    m.pl[m.teams[e.team as usize][e.slot as usize]].pos
}

pub fn entry_words(m: &Match, e: &Entry) -> String {
    let mut num = m.pl[m.teams[e.team as usize][e.slot as usize]].number;
    if e.line == "d" && e.team < 2 {
        let ln = m.lines.at(e.team).arr();
        let bn: Vec<i64> = if ln.is_empty() {
            vu_sim::match_::consts::BENCH_NUMBERS[e.team as usize].to_vec()
        } else {
            let other = ln.at((m.line_on.at(e.team).i() + 1) % ln.len() as i64).arr();
            other.items().iter().map(|x| x.dict().at("number").i()).collect()
        };
        num = bn.get(e.slot as usize).copied().unwrap_or(num);
    }
    let wh = match e.line {
        "o" => " O line",
        "d" => " D line",
        _ => "",
    };
    format!("{} #{}{}", m.names[e.team as usize], num, wh)
}

#[derive(Clone, Debug, PartialEq)]
pub struct RosterRow {
    pub entry: Entry,
    pub number: i64,
    pub quick: f64,
    pub stamina: f64,
}

pub fn roster_rows(m: &Match) -> Vec<RosterRow> {
    pickables(m)
        .into_iter()
        .map(|e| {
            let p = m.teams[e.team as usize][e.slot as usize];
            if e.line == "d" && e.team < 2 {
                let ln = m.lines.at(e.team).arr();
                let (number, kind) = if ln.is_empty() {
                    let (t, s) = (e.team as usize, e.slot as usize);
                    (vu_sim::match_::consts::BENCH_NUMBERS[t][s], vu_sim::match_::consts::LINE_KINDS[t][s].to_string())
                } else {
                    let d = ln.at((m.line_on.at(e.team).i() + 1) % ln.len() as i64).arr().at(e.slot).dict();
                    (d.at("number").i(), d.at("kind").s().to_string())
                };
                let (quick, stamina) = m.entry_qualities(e.team, number, &kind);
                RosterRow { entry: e, number, quick, stamina }
            } else {
                RosterRow { number: m.pl[p].number, quick: m.pl[p].quick, stamina: m.pl[p].endurance, entry: e }
            }
        })
        .collect()
}

pub const PICK_TITLE: &str = "CHOOSE YOUR PLAYER";
pub const PICK_SUB: &str = "Every player takes one, on either team (both on one team is fine)";

#[derive(Clone, Debug)]
pub struct RosterLine {
    pub row: RosterRow,
    pub by: Option<(String, Color)>,
    pub mine: bool,
    pub greyed: bool,
}

pub fn roster_lines(h: &Human, m: &Match) -> Vec<RosterLine> {
    let local = |x: &PickHuman| if x.src.starts_with('j') { x.seat >= 0 } else { !x.src.starts_with("net") };
    let here = h.pick.humans.iter().filter(|x| !x.follower() && local(x)).count();
    roster_rows(m)
        .into_iter()
        .map(|row| {
            let at = h.pick.humans.iter().find(|x| !x.follower() && x.pick.as_ref() == Some(&row.entry));
            let mine = at.is_some_and(|x| local(x));
            let by = at.map(|x| (x.name.clone(), x.col));
            let greyed = by.is_some() && !(mine && here == 1);
            RosterLine { row, by, mine, greyed }
        })
        .collect()
}

pub fn qualities_words(r: &RosterRow) -> String {
    format!("quickness {}, stamina {}", vu_sim::qualities::words(r.quick), vu_sim::qualities::words(r.stamina))
}

pub fn seat_words(m: &Match, seat: i64) -> String {
    seat_text(m, seat)
}

fn text(m: &mut Match, e: &Option<Entry>) -> String {
    let Some(e) = e else { return "watching".into() };
    let mut num = m.pl[m.teams[e.team as usize][e.slot as usize]].number;
    if e.line == "d" && e.team < 2 {
        let bn = m.bench_numbers(e.team);
        num = if e.slot < bn.len() as i64 { bn.at(e.slot).i() } else { num };
    }
    let wh = match e.line {
        "o" => " O line",
        "d" => " D line",
        _ => "",
    };
    format!("{} #{}{}", m.names[e.team as usize], num, wh)
}

fn seat_text(m: &Match, seat: i64) -> String {
    if seat < 0 || seat >= m.seats.len() as i64 {
        return "watching".into();
    }
    let e = m.seats.at(seat).dict();
    let (team, slot, line) = (e.at("team").i(), e.at("slot").i(), e.at("line").s().to_string());
    let mut num = m.pl[m.teams[team as usize][slot as usize]].number;
    if line != "both" && m.lines.at(team).arr().len() > 1 {
        num = m.lines.at(team).arr().at(if line == "o" { 0 } else { 1 }).arr().at(slot).dict().at("number").i();
    }
    let l = match line.as_str() {
        "o" => "O line",
        "d" => "D line",
        _ => "every point",
    };
    format!("{} #{}, {}{}", m.names[team as usize], num, l, if m.seat_plays(seat) { "" } else { " (resting this point)" })
}

fn entry_of(e: &Dict) -> Entry {
    let line = match &*e.at("line").s() {
        "o" => "o",
        "d" => "d",
        _ => "both",
    };
    Entry { team: e.at("team").i(), slot: e.at("slot").i(), line }
}

fn taken(hs: &[PickHuman], e: &Entry, me: usize) -> bool {
    hs.iter().enumerate().any(|(i, o)| i != me && !o.follower() && o.pick.as_ref() == Some(e))
}

pub fn entry_near(m: &Match, at: GV3) -> Option<Entry> {
    nearest(m, at, 3.0, &[], None)
}

fn nearest(m: &Match, at: GV3, within: f64, hs: &[PickHuman], me: Option<usize>) -> Option<Entry> {
    let mut best = None;
    let mut bd = within;
    for e in pickables(m) {
        if let Some(me) = me {
            if taken(hs, &e, me) {
                continue;
            }
        }
        let p = pos(m, &e);
        let d = GV3::new(at.x as f64, 0.0, at.z as f64).distance_to(GV3::new(p.x as f64, 0.0, p.z as f64));
        if d < bd {
            bd = d;
            best = Some(e);
        }
    }
    best
}

fn axes(m: &Match) -> (GV3, GV3) {
    let d = m.dir[m.human_team.max(0) as usize] as f64;
    (GV3::new(0.0, 0.0, d), GV3::new(d, 0.0, 0.0))
}

impl Human {

    pub fn pick_sync(&mut self) {
        let own_kb = self.kb_own_seat();
        let mut want: Vec<(&'static str, String)> = vec![];
        if own_kb {
            want.push(("keys", "this keyboard".into()));
        }
        if self.pad_device() >= 0 {
            want.push(("pad1", "pad 1".into()));
        }
        if self.pad2_device() >= 0 && (!own_kb || self.plan_pads.len() >= 2) {
            want.push(("pad2", "pad 2".into()));
        }
        let several = self.plan_several_here();
        if !own_kb && !several {
            want.push(("keys", "this keyboard".into()));
        }
        let old = std::mem::take(&mut self.pick.humans);
        let mut hs: Vec<PickHuman> = vec![];
        for (src, name) in want {
            let mut h = old.iter().find(|o| o.src == src).cloned().unwrap_or(PickHuman {
                src,
                name: String::new(),
                lead: src,
                pick: None,
                ring: None,
                seat: -1,
                flick: false,
                col: Color::WHITE,
                team: None,
                colour: String::new(),
            });
            h.name = self.plan_name_of_src(src).unwrap_or(name);
            h.lead = src;
            h.colour = self.plan_colour_of_src(src).unwrap_or_default();
            h.col = colour_or(&h.colour, hs.len());
            h.team = None;
            hs.push(h);
        }
        let groups: &[&[&str]] = if own_kb || several { &[] } else { LOCAL_GROUPS[self.s.local_groups.clamp(0, 4) as usize] };
        for g in groups {
            let in_g: Vec<usize> = g.iter().filter_map(|s| hs.iter().position(|h| h.src == *s)).collect();
            let Some(&first) = in_g.first() else { continue };
            let mut names: Vec<String> = vec![];
            for &i in &in_g {
                if !names.contains(&hs[i].name) {
                    names.push(hs[i].name.clone());
                }
            }
            hs[first].name = names.join(" + ");
            let lead = hs[first].src;
            for &i in &in_g {
                hs[i].lead = lead;
            }
        }
        let mut net_list: Vec<(&'static str, String, String)> = vec![];
        let second_of = |seat: i8, name: &str, me: &Human| me.second.iter().find(|e| e.seat == seat).map(|_| (net_src2(seat), format!("{name} pad 2"), String::new()));
        if self.remote2.is_some() {
            let local_leads = hs.iter().filter(|h| h.lead == h.src).count();
            if local_leads < 2 {
                net_list.push(("net1", self.remote2_name.clone(), self.remote2_colour.clone()));
            }
            net_list.extend(second_of(1, &self.remote2_name, self));
        }
        for e in &self.extra {
            net_list.push((net_src(e.seat), e.name.clone(), e.colour.clone()));
            net_list.extend(second_of(e.seat, &e.name, self));
        }
        for (src, name, colour) in net_list {
            let mut h = old.iter().find(|o| o.src == src).cloned().unwrap_or(PickHuman {
                src,
                name: String::new(),
                lead: src,
                pick: None,
                ring: None,
                seat: -1,
                flick: false,
                col: Color::WHITE,
                team: None,
                colour: String::new(),
            });
            h.name = name;
            h.lead = src;
            h.colour = colour;
            h.col = colour_or(&h.colour, hs.len());
            hs.push(h);
        }
        self.pick.humans = hs;
    }

    fn pick_net1_stale(&self) -> bool {
        let mut listed: Vec<&str> = self.pick.humans.iter().filter(|h| net_seat_of(h.src).is_some()).map(|h| h.src).collect();
        let mut want: Vec<&str> = self.extra.iter().map(|e| net_src(e.seat)).collect();
        if self.remote2.is_some() && self.pick.humans.iter().filter(|h| h.lead == h.src && net_seat_of(h.src).is_none()).count() < 2 {
            want.push("net1");
        }
        want.extend(self.second.iter().map(|e| net_src2(e.seat)));
        listed.sort();
        want.sort();
        listed != want
    }

    pub fn pick_humans_line(&self, m: &mut Match) -> String {
        let mut parts = vec![];
        for h in self.pick.humans.iter().filter(|h| !h.follower()) {
            let what = if self.pick.on && h.pick.is_some() {
                text(m, &h.pick)
            } else if self.pick.on {
                CHOOSING.to_string()
            } else if h.seat >= 0 {
                let tm = m.seats.at(h.seat).dict().at("team").i();
                format!("plays {}", m.names[tm as usize])
            } else {
                "watching".to_string()
            };
            parts.push(format!("{}: {}", h.name, what));
        }
        parts.join("   ·   ") + &if self.pick.on { format!("    ({}: begin)", iq_pad::hints::hint(&BEGIN, self.hint_kind())) } else { String::new() }
    }

    pub fn pick_open(&mut self, m: &mut Match) {
        self.pick_sync();
        if !self.pick.on {
            self.pick.huddle = m.huddle_open;
            m.huddle_open = false;
        }
        self.pick.on = true;
        self.pick.cam_due = true;
        let can = pickables(m);
        for i in 0..self.pick.humans.len() {
            let h = &mut self.pick.humans[i];
            let last = h.pick.take().filter(|p| can.contains(p));
            h.ring = if h.lead == h.src { last } else { None };
        }
        self.pick.note.clear();
        if m.multi() {
            m.seats = Arr::new();
            m.refresh_seats();
        }
        if self.pick.auto {
            let mut k = 0usize;
            for i in 0..self.pick.humans.len() {
                if self.pick.humans[i].follower() {
                    continue;
                }
                let side: Vec<Entry> = pickables(m).into_iter().filter(|e| e.team == (k % 2) as i64).collect();
                if side.len() > 2 + k / 2 {
                    self.pick.humans[i].pick = Some(side[2 + k / 2].clone());
                }
                k += 1;
            }
            self.pick.auto_at = Some(self.frame + 120);
        }
    }

    fn pick_move(&mut self, m: &Match, i: usize, dir: (f64, f64)) {
        let (sr, su) = axes(m);
        let want = (sr * dir.0 - su * dir.1).normalized();
        let hs = self.pick.humans.clone();
        let Some(ring) = hs[i].ring.clone() else {
            self.pick.humans[i].ring = nearest(m, GV3::ZERO, 1e9, &hs, Some(i));
            return;
        };
        let from = pos(m, &ring);
        let mut best = None;
        let mut bs = 1e9;
        for e in pickables(m) {
            if e == ring || taken(&hs, &e, i) {
                continue;
            }
            let mut to = pos(m, &e) - from;
            to.y = 0.0;
            let d = to.length();
            if d < 0.1 {
                continue;
            }
            let c = to.normalized().dot(want);
            if c < 0.5 {
                continue;
            }
            let score = d * (2.0 - c);
            if score < bs {
                bs = score;
                best = Some(e);
            }
        }
        if best.is_some() {
            self.pick.humans[i].ring = best;
        }
    }

    fn pick_take(&mut self, m: &mut Match, i: usize) {
        let Some(e) = self.pick.humans[i].ring.clone() else { return };
        for (k, o) in self.pick.humans.iter().enumerate() {
            if k != i && o.pick.as_ref() == Some(&e) {
                self.pick.note = format!("{} is taken: pick another", text(m, &Some(e)));
                return;
            }
        }
        self.pick.humans[i].pick = Some(e.clone());
        self.pick.note = format!("{}: {}", self.pick.humans[i].name, text(m, &Some(e)));
    }

    pub fn pick_human_of(&self, ev: &RawEv) -> Option<usize> {
        let src = match ev {
            RawEv::Pad(pe) => {
                let d = match pe {
                    PadEvent::Button { device, .. } | PadEvent::Motion { device, .. } => *device,
                };
                if d == self.pad_device() {
                    "pad1"
                } else if d == self.pad2_device() {
                    "pad2"
                } else {
                    return None;
                }
            }
            _ => "keys",
        };
        let i = self.pick.human(src)?;
        Some(self.pick.lead_of(i))
    }

    pub fn pick_event(&mut self, sim: &mut Match, ev: &RawEv) {
        let Some(i) = self.pick_human_of(ev) else {
            if let RawEv::Key { code, pressed: true, echo: false, .. } = ev {
                if *code == 71 {
                    self.pick_begin(sim, None);
                }
            }
            return;
        };
        match ev {
            RawEv::MouseMove { ground, .. } | RawEv::MouseButton { right: false, pressed: true, ground } => {
                if matches!(ev, RawEv::MouseButton { .. }) {
                    if let Some(e) = self.pick_click.take().and_then(|p| pick_hit(sim, p)) {
                        self.pick.humans[i].ring = Some(e);
                        self.pick_take(sim, i);
                        return;
                    }
                }
                if let Some(at) = ground {
                    let hs = self.pick.humans.clone();
                    if let Some(near) = nearest(sim, *at, 3.0, &hs, Some(i)) {
                        self.pick.humans[i].ring = Some(near);
                    }
                }
                if matches!(ev, RawEv::MouseButton { .. }) {
                    self.pick_take(sim, i);
                }
            }
            RawEv::Key { code, pressed: true, echo: false, shift, .. } => {
                use crate::input::kc;
                use vu_sim::key_throw::keys as gk;
                match *code {
                    c if c == gk::UP || c == kc::W => self.pick_move(sim, i, (0.0, -1.0)),
                    c if c == gk::DOWN || c == kc::S => self.pick_move(sim, i, (0.0, 1.0)),
                    c if c == gk::LEFT || c == kc::A => self.pick_move(sim, i, (-1.0, 0.0)),
                    c if c == gk::RIGHT || c == kc::D => self.pick_move(sim, i, (1.0, 0.0)),
                    c if c == kc::TAB => self.pick_cycle(sim, i, if *shift { -1 } else { 1 }),
                    c if c == kc::ENTER || c == gk::KP_ENTER || c == kc::SPACE => {
                        if self.pick.humans[i].ring.is_none() {
                            self.pick_move(sim, i, (0.0, 0.0));
                        }
                        self.pick_take(sim, i);
                    }
                    c if c == kc::BACKSPACE || c == kc::DELETE => self.pick.humans[i].pick = None,
                    71 => self.pick_begin(sim, Some(i)),
                    _ => {}
                }
            }
            RawEv::Pad(pe @ PadEvent::Button { device, pressed: true, .. }) => {
                use crate::bindings::jb;
                let second = self.binds_is_second(*device);
                let tr = if second { self.bind2.translate(*pe) } else { self.bind1.translate(*pe) };
                let Some(PadEvent::Button { index, .. }) = tr else { return };
                match index {
                    jb::DPAD_UP => self.pick_move(sim, i, (0.0, -1.0)),
                    jb::DPAD_DOWN => self.pick_move(sim, i, (0.0, 1.0)),
                    jb::DPAD_LEFT => self.pick_move(sim, i, (-1.0, 0.0)),
                    jb::DPAD_RIGHT => self.pick_move(sim, i, (1.0, 0.0)),
                    jb::A => {
                        if self.pick.humans[i].ring.is_none() {
                            self.pick_move(sim, i, (0.0, 0.0));
                        }
                        self.pick_take(sim, i);
                    }
                    jb::B => self.pick.humans[i].pick = None,
                    jb::START => self.pick_begin(sim, Some(i)),
                    _ => {}
                }
            }
            _ => {}
        }
    }

    pub fn pick_sticks(&mut self, m: &Match) {
        for i in 0..self.pick.humans.len() {
            let src = self.pick.humans[i].src;
            if src == "keys" {
                continue;
            }
            let l = if let Some(seat) = net_seat_of(src) {
                let Some(rp) = self.net_pad_d(seat, net_pad_of(src).map_or(0, |p| p.1)) else { continue };
                GV2::new(rp.ls.0 as f64, rp.ls.1 as f64)
            } else {
                let dev = if src == "pad1" { self.pad_device() } else { self.pad2_device() };
                if dev < 0 {
                    continue;
                }
                self.read_pad_pub(dev).0
            };
            let lead = self.pick.lead_of(i);
            let len = l.length();
            if len > 0.6 && !self.pick.humans[i].flick {
                let n = l.normalized();
                self.pick_move(m, lead, (n.x as f64, n.y as f64));
            }
            self.pick.humans[i].flick = len > 0.3;
        }
    }

    pub fn pick_remote_button(&mut self, sim: &mut Match, seat: i8, d: usize, index: i64, pressed: bool) {
        use crate::bindings::jb;
        let Some(i) = self.pick.human(net_src_d(seat, d)) else { return };
        if !pressed {
            return;
        }
        if let Some(e) = code_entry(index) {
            self.pick.humans[i].ring = Some(e);
            self.pick_take(sim, i);
            return;
        }
        match index {
            jb::DPAD_UP => self.pick_move(sim, i, (0.0, -1.0)),
            jb::DPAD_DOWN => self.pick_move(sim, i, (0.0, 1.0)),
            jb::DPAD_LEFT => self.pick_move(sim, i, (-1.0, 0.0)),
            jb::DPAD_RIGHT => self.pick_move(sim, i, (1.0, 0.0)),
            NET_PICK_NEXT => self.pick_cycle(sim, i, 1),
            NET_PICK_PREV => self.pick_cycle(sim, i, -1),
            jb::A => {
                if self.pick.humans[i].ring.is_none() {
                    self.pick_move(sim, i, (0.0, 0.0));
                }
                self.pick_take(sim, i);
            }
            jb::B => self.pick.humans[i].pick = None,
            _ => {}
        }
    }

    fn pick_cycle(&mut self, m: &Match, i: usize, step: i64) {
        let mut list = pickables(m);
        list.sort_by_key(|e| e.team);
        let hs = self.pick.humans.clone();
        let free: Vec<Entry> = list.into_iter().filter(|e| !taken(&hs, e, i)).collect();
        if free.is_empty() {
            return;
        }
        let n = free.len() as i64;
        let at = hs[i].ring.as_ref().and_then(|r| free.iter().position(|e| e == r)).map_or(if step > 0 { -1 } else { 0 }, |k| k as i64);
        self.pick.humans[i].ring = Some(free[(at + step).rem_euclid(n) as usize].clone());
    }

    pub fn net_seat(&self, joiner: i8, d: usize) -> Option<i64> {
        let src = net_src_d(joiner, d);
        self.pick.humans.iter().find(|h| h.src == src).map(|h| h.seat).filter(|&s| s >= 0)
    }

    pub fn pick_wire(&self, joiner_src: &str) -> vu_net::proto::Msg {
        use vu_net::proto::{Msg, PickWire};
        let enc = |e: &Option<Entry>| e.as_ref().map(|e| (e.team as i8, e.slot as i8, match e.line { "o" => 1u8, "d" => 2, _ => 0 }));
        let mut humans = vec![];
        let mut you = -1i8;
        if self.pick.on {
            for h in self.pick.humans.iter().filter(|h| !h.follower()) {
                if you < 0 && net_seat_of(joiner_src).is_some() && net_seat_of(h.src) == net_seat_of(joiner_src) {
                    you = humans.len() as i8;
                }
                humans.push(PickWire { name: h.name.clone(), pick: enc(&h.pick), ring: enc(&h.ring), colour: h.colour.clone() });
            }
        }
        Msg::Pick { on: self.pick.on, you, note: if self.pick.on { self.pick.note.clone() } else { String::new() }, humans }
    }

    pub fn pick_from_net(&mut self, on: bool, you: i8, note: String, humans: Vec<vu_net::proto::PickWire>) {
        const SRC: [&str; 16] = ["j0", "j1", "j2", "j3", "j4", "j5", "j6", "j7", "j8", "j9", "j10", "j11", "j12", "j13", "j14", "j15"];
        let dec = |e: &Option<(i8, i8, u8)>| e.map(|(t, s, l)| Entry { team: (t as i64).clamp(0, 1), slot: (s as i64).clamp(0, 6), line: match l { 1 => "o", 2 => "d", _ => "both" } });
        self.pick.on = on && !humans.is_empty();
        self.pick.note = note;
        self.pick.humans = humans
            .iter()
            .take(SRC.len())
            .enumerate()
            .map(|(k, w)| PickHuman {
                src: SRC[k],
                name: w.name.clone(),
                lead: SRC[k],
                pick: dec(&w.pick),
                ring: dec(&w.ring),
                seat: if k as i8 == you && self.pick.on { 0 } else { -1 },
                flick: false,
                col: colour_or(&w.colour, k),
                team: None,
                colour: w.colour.clone(),
            })
            .collect();
        if !self.pick.on {
            self.pick.humans.clear();
        }
        if crate::netplay::net_log() {
            let parts: Vec<String> = self.pick.humans.iter().map(|h| {
                let t = |e: &Option<Entry>| e.as_ref().map_or("-".to_string(), |e| format!("{}/{}{}", e.team, e.slot, e.line));
                format!("{} pick {} ring {}{}", h.name, t(&h.pick), t(&h.ring), if h.seat >= 0 { " (me)" } else { "" })
            }).collect();
            eprintln!("[pick-join f={}] on={} note=\"{}\" | {}", self.frame, self.pick.on, self.pick.note, parts.join(" | "));
        }
    }

    pub fn pick_tick(&mut self, m: &mut Match) {
        if self.pick.on && self.pick_net1_stale() {
            self.pick_sync();
            self.log_pick(m, "pick humans changed");
        }
        if let Some(t) = self.pick.test.clone() {
            if !self.pick.test_done && self.frame >= 1 {
                self.pick.test_done = true;
                if t == "pickup" {
                    m.start_pickup(false);
                }
                self.pick_open(m);
            }
        }
        if self.pick.on && self.pick.auto_at.is_some_and(|f| self.frame >= f) {
            self.pick.auto_at = None;
            self.pick_start(m);
        }
        if !self.pick.on && self.pick.hosting && !m.practice.is_empty() && !self.pick.practice.is_empty() && !self.menu_up {
            self.pick_sync();
            if m.practice != self.pick.practice && self.pick.leads() >= 2 {
                self.pick_open(m);
            }
        }
    }

    pub fn pick_begin(&mut self, m: &mut Match, by: Option<usize>) {
        let by = by.map(|i| self.pick.lead_of(i));
        let (waiting, _) = pick_gate(&self.pick.humans, by);
        if !waiting.is_empty() {
            self.pick.note = format!("Waiting for: {}. {} begins when everyone has chosen a player", waiting.join(", "), iq_pad::hints::hint(&BEGIN, self.hint_kind()));
            return;
        }
        self.pick_start(m);
    }

    pub fn pick_start(&mut self, m: &mut Match) {
        if !self.pick.on {
            return;
        }
        self.pick.on = false;
        let md = mode(m);
        self.pick.practice = if md == "practice" { m.practice.clone() } else { String::new() };
        m.huddle_open = self.pick.huddle && m.phase == Phase::LINE_UP;
        self.pick.note.clear();
        for h in self.pick.humans.iter_mut() {
            h.seat = -1;
        }
        self.pick.group_active.clear();
        for h in self.pick.humans.iter_mut() {
            if h.follower() {
                h.pick = None;
            }
        }
        self.pick_fill(m);
        let mut teams_in = [false, false];
        for h in self.pick.humans.iter_mut() {
            if let Some(p) = &h.pick {
                teams_in[p.team as usize] = true;
            }
        }
        if md == "practice" && (teams_in[0] || teams_in[1]) {
            m.seats = Arr::new();
            m.practice_two = teams_in[0] && teams_in[1] && TWO_PRACTICES.contains(&m.practice.as_str());
            let p = m.practice.clone();
            m.start_practice(&p, 1);
        }
        let seats = Arr::new();
        let (scheme, show_path) = (self.pad.scheme.clone(), self.pad.show_path);
        let mut teams_of_gp: [Option<i64>; 16] = [None; 16];
        for i in 0..self.pick.humans.len() {
            let Some(p) = self.pick.humans[i].pick.clone() else { continue };
            self.pick.humans[i].seat = seats.len() as i64;
            seats.push(e_dict(&p));
            if let Some(g) = self.pick.gp_index(i) {
                teams_of_gp[g] = Some(p.team);
            }
        }
        for i in 0..self.pick.humans.len() {
            if self.pick.humans[i].follower() {
                let l = self.pick.lead_of(i);
                self.pick.humans[i].seat = self.pick.humans[l].seat;
            }
        }
        for (g, t) in teams_of_gp.iter().enumerate() {
            let gp: &mut Gamepad = self.gp_mut(g);
            gp.team = t.unwrap_or(-1);
            if t.is_some() {
                gp.scheme = scheme.clone();
                gp.show_path = show_path;
            }
        }
        if md == "practice" {
            let ht = m.human_team.max(0);
            m.human_team = ht;
            m.human_team2 = if teams_in[(1 - ht) as usize] { 1 - ht } else { -1 };
        } else {
            m.human_team = if teams_in[0] { 0 } else if teams_in[1] { 1 } else { -1 };
            m.human_team2 = if teams_in[0] && teams_in[1] { 1 } else { -1 };
        }
        if md == "match" {
            m.own_want = true;
        }
        m.seats = seats;
        m.refresh_seats();
        m.switch_human();
        self.pad.paused = false;
        self.pick.cam_due = true;
        let line = self.pick_humans_line(m);
        m.say(&format!("Play: {line}"));
        self.log_pick(m, "pick start");
    }

    pub fn pick_fill(&mut self, m: &Match) {
        let can = pickables(m);
        for i in 0..self.pick.humans.len() {
            if self.pick.humans[i].follower() || self.pick.humans[i].pick.is_some() {
                continue;
            }
            let hs = self.pick.humans.clone();
            if let Some(r) = hs[i].ring.clone().filter(|r| r.line != "d" && can.contains(r) && !taken(&hs, r, i)) {
                self.pick.humans[i].pick = Some(r);
                continue;
            }
            let mut count = [0usize; 2];
            for o in self.pick.humans.iter().filter(|o| !o.follower()) {
                if let Some(p) = &o.pick {
                    count[p.team.clamp(0, 1) as usize] += 1;
                }
            }
            let team = self.pick.humans[i].team.unwrap_or(if count[0] != count[1] { (count[0] > count[1]) as i64 } else { 0 });
            let hs = self.pick.humans.clone();
            let free = |t: i64| can.iter().find(|e| e.team == t && e.line != "d" && !taken(&hs, e, i)).cloned();
            let got = free(team).or_else(|| free(1 - team));
            if let Some(e) = got {
                self.pick.humans[i].pick = Some(e);
            }
        }
    }

    pub fn leave_second_seat(&mut self, m: &mut Match) {
        let mut gone: Vec<i64> = vec![];
        for i in 0..self.pick.humans.len() {
            if self.pick.gp_index(i) == Some(1) {
                let s = self.pick.humans[i].seat;
                if s >= 0 && !gone.contains(&s) {
                    gone.push(s);
                }
            }
        }
        for i in 0..self.pick.humans.len() {
            if self.pick.gp_index(i) == Some(1) {
                self.pick.humans[i].seat = -1;
                self.pick.humans[i].pick = None;
                self.pick.humans[i].ring = None;
            }
        }
        gone.sort_unstable_by(|a, b| b.cmp(a));
        for &s in &gone {
            if (s as usize) < m.seats.len() {
                m.seats.remove_at(s as usize);
            }
            for h in self.pick.humans.iter_mut() {
                if h.seat > s {
                    h.seat -= 1;
                }
            }
            if m.cur_seat == s {
                m.cur_seat = -1;
            } else if m.cur_seat > s {
                m.cur_seat -= 1;
            }
        }
        self.pad2.team = -1;
        m.human_team2 = -1;
        m.refresh_seats();
        m.switch_human();
    }

    pub fn log_pick(&self, m: &mut Match, label: &str) {
        if self.pick.humans.is_empty() {
            return;
        }
        let mut parts = vec![];
        for (i, h) in self.pick.humans.iter().enumerate() {
            let t = |e: &Option<Entry>| match e {
                Some(e) => format!("{}/{}{}", e.team, e.slot, e.line),
                None => "-".to_string(),
            };
            let (pk, rg) = (t(&h.pick), t(&h.ring));
            let (seat, plays) = (h.seat, if h.seat >= 0 { m.seat_plays(h.seat) } else { false });
            let pl = if seat >= 0 { m.seat_player(seat).map(|p| format!("#{} at ({:.1},{:.1})", m.pl[p].number, m.pl[p].pos.x, m.pl[p].pos.z)).unwrap_or_default() } else { String::new() };
            parts.push(format!("{}={} pick {} ring {} seat {} plays {} {}{}", h.name, h.src, pk, rg, seat, plays, pl, if self.pick.gp_index(i).is_some() { "" } else { " (no gamepad)" }));
        }
        eprintln!(
            "[pick f={}] {label}: picking={} mode={} multi={} seats={} human_team={} human_team2={} note=\"{}\" | {}",
            self.frame, self.pick.on, mode(m), m.multi(), m.seats.len(), m.human_team, m.human_team2, self.pick.note, parts.join(" | ")
        );
    }
}

struct MarkV {
    pos: GV3,
    col: Color,
    name: String,
    kind: &'static str,
    me: bool,
}

fn local_me(h: &Human) -> Option<usize> {
    h.pick.humans.iter().position(|x| x.seat >= 0)
}

fn view(h: &Human, m: &mut Match) -> (Vec<MarkV>, Vec<(String, Color, String, bool)>) {
    let me = local_me(h);
    let is_me = |i: usize| me.is_some_and(|me| i == me || h.pick.lead_of(me) == i);
    let mut marks = vec![];
    for (i, x) in h.pick.humans.iter().enumerate() {
        if x.follower() {
            continue;
        }
        if h.pick.on {
            if let Some(p) = &x.pick {
                marks.push(MarkV { pos: pos(m, p), col: x.col, name: x.name.clone(), kind: "pick", me: is_me(i) });
            }
            if let Some(r) = &x.ring {
                if !same(&x.ring, &x.pick) {
                    marks.push(MarkV { pos: pos(m, r), col: x.col, name: x.name.clone(), kind: "point", me: is_me(i) });
                }
            }
        } else if x.seat >= 0 && x.seat < m.seats.len() as i64 {
            let mut e = entry_of(&m.seats.at(x.seat).dict());
            let plays = m.seat_plays(x.seat);
            e.line = if !plays && e.line != "both" { "d" } else { "o" };
            marks.push(MarkV { pos: pos(m, &e), col: x.col, name: x.name.clone(), kind: if plays { "seat" } else { "rest" }, me: is_me(i) });
        }
    }
    let mut legend = vec![];
    for (i, x) in h.pick.humans.iter().enumerate() {
        if x.follower() {
            continue;
        }
        let what = if h.pick.on && x.pick.is_some() {
            text(m, &x.pick)
        } else if h.pick.on {
            CHOOSING.into()
        } else if x.seat >= 0 {
            seat_text(m, x.seat)
        } else {
            "watching".into()
        };
        legend.push((x.name.clone(), x.col, what, is_me(i)));
    }
    (marks, legend)
}

pub fn pick_legend(h: &Human, m: &mut Match) -> Vec<String> {
    view(h, m).1.into_iter().map(|(name, _, what, _)| format!("{name}: {what}")).collect()
}

pub const BEGIN: iq_pad::hints::Ctl = iq_pad::hints::Ctl::new("G", "Start");
pub const TAKE: iq_pad::hints::Ctl = iq_pad::hints::Ctl::new("click", "A");

pub fn pick_hint(kind: iq_pad::InputKind, hosting: bool) -> String {
    let (moves, take) = match kind {
        iq_pad::InputKind::KeyboardMouse => ("arrows or Tab: move", "Space or a click: take"),
        _ => ("D-pad: move", "A: take"),
    };
    if hosting {
        format!("CHOOSE YOUR PLAYER  ·  {moves}  ·  {take}  ·  {}: play", iq_pad::hints::hint(&BEGIN, kind))
    } else {
        format!("CHOOSE YOUR PLAYER  ·  {moves}  ·  {take}  ·  you may change until the host begins")
    }
}

#[derive(Clone, Default)]
struct PickScreen {
    rows: Vec<(Vec2, Vec2, Entry)>,
    map: Option<(Vec2, f32, f32, Vec3, Vec3, f32, f32)>,
}

static SCREEN: std::sync::Mutex<Option<PickScreen>> = std::sync::Mutex::new(None);

pub(crate) fn screen_rows(rows: Vec<(Vec2, Vec2, Entry)>) {
    if let Ok(mut s) = SCREEN.lock() {
        s.get_or_insert_with(Default::default).rows = rows;
    }
}

pub fn screen_map(o: Vec2, mw: f32, mh: f32, r: Vec3, f: Vec3, across: f32, along: f32) {
    if let Ok(mut s) = SCREEN.lock() {
        s.get_or_insert_with(Default::default).map = Some((o, mw, mh, r, f, across, along));
    }
}

pub fn pick_hit(m: &Match, p: Vec2) -> Option<Entry> {
    let s = SCREEN.lock().ok()?.clone()?;
    for (at, size, e) in &s.rows {
        if p.x >= at.x && p.x <= at.x + size.x && p.y >= at.y && p.y <= at.y + size.y {
            return Some(e.clone());
        }
    }
    let (o, mw, mh, r, f, across, along) = s.map?;
    let mut best: Option<(f32, Entry)> = None;
    for e in pickables(m) {
        let q = pos(m, &e);
        let q = Vec3::new(q.x as f32, 0.0, q.z as f32);
        let at = o + Vec2::new((0.5 + q.dot(r) / across) * mw, (0.5 - q.dot(f) / along) * mh);
        let d = at.distance(p);
        if d < 12.0 && best.as_ref().is_none_or(|b| d < b.0) {
            best = Some((d, e));
        }
    }
    best.map(|b| b.1)
}

pub const NET_PICK_ENTRY: i64 = 0x40;
pub const NET_PICK_NEXT: i64 = 0x71;
pub const NET_PICK_PREV: i64 = 0x72;

pub fn entry_code(e: &Entry) -> i64 {
    let l = match e.line {
        "o" => 1,
        "d" => 2,
        _ => 0,
    };
    NET_PICK_ENTRY + l * 16 + e.team.clamp(0, 1) * 8 + e.slot.clamp(0, 7)
}

pub fn code_entry(code: i64) -> Option<Entry> {
    let c = code - NET_PICK_ENTRY;
    if !(0..48).contains(&c) {
        return None;
    }
    let line = match c / 16 {
        1 => "o",
        2 => "d",
        _ => "both",
    };
    Some(Entry { team: (c % 16) / 8, slot: c % 8, line })
}

pub fn pick_status(h: &Human) -> String {
    let (waiting, ready) = pick_gate(&h.pick.humans, None);
    let ready = if ready.is_empty() { String::new() } else { format!(". Ready: {}", ready.join(", ")) };
    let begin = iq_pad::hints::hint(&BEGIN, h.hint_kind());
    match (waiting.is_empty(), h.pick.hosting) {
        (true, true) => format!("Everyone has chosen: {begin} to play"),
        (true, false) => "Everyone has chosen: the host begins".into(),
        (false, true) => format!("Still choosing: {}{ready}. {begin} begins when the others have chosen", waiting.join(", ")),
        (false, false) => format!("Still choosing: {}{ready}. The host begins when everyone has chosen", waiting.join(", ")),
    }
}

fn pick_gate(hs: &[PickHuman], by: Option<usize>) -> (Vec<String>, Vec<String>) {
    let leads: Vec<usize> = (0..hs.len()).filter(|&i| !hs[i].follower()).collect();
    if leads.is_empty() {
        return (vec![], vec![]);
    }
    let names: Vec<String> = leads.iter().map(|&i| hs[i].name.clone()).collect();
    let seats: Vec<&str> = names.iter().map(|n| n.as_str()).collect();
    let at = by.and_then(|b| leads.iter().position(|&i| i == b));
    let mut room = iq_lobby::Room::host(crate::ui::room::GAME, iq_lobby::StartRule::HostDecides, &names[at.unwrap_or(0)], &seats, at.unwrap_or(0), None, 0, vec![]);
    room.guests_ready = true;
    for (k, &i) in leads.iter().enumerate() {
        room.set_member(k, Some(iq_lobby::Member { name: hs[i].name.clone(), ready: hs[i].pick.is_some(), ..Default::default() }));
    }
    if at.is_none() {
        room.host_seat = None;
    }
    let ready = leads.iter().filter(|&&i| hs[i].pick.is_some()).map(|&i| hs[i].name.clone()).collect();
    (room.guests_not_ready(), ready)
}

pub fn map_marks(h: &Human, m: &mut Match) -> Vec<crate::play_hud::Mark> {
    if h.pick.humans.iter().all(|x| x.pick.is_none() && x.seat < 0) && !h.pick.on {
        return vec![];
    }
    view(h, m).0.into_iter().map(|k| crate::play_hud::Mark { pos: k.pos, col: k.col, filled: k.kind != "point", me: k.me }).collect()
}

pub struct PickPlugin;

impl Plugin for PickPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Update, (host_flag, draw_pick.in_set(CanvasSet::Draw).after(crate::card::draw_card)));
    }
}

fn host_flag(net: Option<Res<crate::netplay::NetStatus>>, mut h: ResMut<Human>) {
    let host = net.is_some_and(|n| n.role == Some(crate::netplay::NetRole::Host)) || std::env::var("VU_PICK_TEST").is_ok() || h.pick.local;
    if h.pick.hosting != host {
        h.pick.hosting = host;
    }
}

pub(crate) fn draw_pick(
    mut cv: ResMut<Canvas>,
    h: Option<Res<Human>>,
    mut sim: NonSendMut<Sim>,
    time: Res<Time<Real>>,
    cams: Query<(&Camera, &GlobalTransform), With<crate::MainCam>>,
) {
    let Some(h) = h else { return };
    if h.pick.humans.iter().all(|x| x.pick.is_none() && x.seat < 0) && !h.pick.on {
        return;
    }
    let cv = &mut *cv;
    let size = cv.size;
    let (marks, legend) = view(&h, &mut sim.m);
    let pulse = 0.85 + 0.15 * ((time.elapsed_secs_f64() * 1000.0 / 160.0).sin() as f32);
    let legend_w = 320.0f32;
    let legend_at = if legend.is_empty() { None } else { cv.place(Vec2::new(size.x - legend_w - 18.0, 70.0), Vec2::new(legend_w + 8.0, legend.len() as f32 * 22.0 + 10.0)) };
    let hint = pick_hint(h.hint_kind(), h.pick.hosting);
    let hint = hint.as_str();
    let status = pick_status(&h);
    let mut hint_at = None;
    if h.pick.on {
        let w = [hint, status.as_str(), h.pick.note.as_str()].iter().map(|t| cv.text_width(t, 17.0)).fold(0.0f32, f32::max);
        let rows = if h.pick.note.is_empty() { 2.0 } else { 3.0 };
        hint_at = cv.place(Vec2::new(216.0, size.y - 115.0), Vec2::new(w + 8.0, 23.0 * rows + 6.0));
    }
    if let Ok((cam, gt)) = cams.single() {
        if let Some(vp) = cam.logical_viewport_size() {
            let to = |w: Vec3| -> Option<Vec2> {
                let q = cam.world_to_viewport(gt, w).ok()?;
                Some(Vec2::new(q.x / vp.x * size.x, q.y / vp.y * size.y))
            };
            for mk in &marks {
                let (c0, scale) = match mk.kind {
                    "point" => (mk.col.with_alpha(0.75), 0.75 * pulse),
                    "pick" => (mk.col, 1.0),
                    "seat" => (mk.col, if !mk.me { 1.0 } else { 1.0 + 0.12 * pulse }),
                    _ => (mk.col.with_alpha(0.8), 0.9),
                };
                let (cx, cz) = (mk.pos.x, mk.pos.z);
                for (r, w) in [(0.85f32, 4.0f32), (0.95, 2.0), (0.75, 2.0)] {
                    let pts: Vec<Vec2> = (0..=28)
                        .filter_map(|k| {
                            let a = k as f32 / 28.0 * std::f32::consts::TAU;
                            to(Vec3::new(cx + r * scale * a.cos(), 0.05, cz + r * scale * a.sin()))
                        })
                        .collect();
                    cv.polyline(&pts, c0, w);
                }
                if matches!(mk.kind, "pick" | "rest") {
                    if let Some(q) = to(Vec3::new(cx, 2.6, cz)) {
                        let tw = cv.text_width(&mk.name, 16.0) + 12.0;
                        let want = q - Vec2::new(tw * 0.5, 16.0);
                        if let Some(at) = cv.place(want, Vec2::new(tw, 22.0)) {
                            cv.rect(at, Vec2::new(tw, 22.0), Color::srgba(0.0, 0.0, 0.0, 0.55));
                            cv.string(at + Vec2::new(6.0, 16.0), &mk.name, Align::Left, -1.0, 16.0, mk.col);
                            if at.distance(want) >= 1.0 {
                                let from = Vec2::new(q.x.clamp(at.x, at.x + tw), if q.y > at.y { at.y + 22.0 } else { at.y });
                                if let Some(feet) = to(Vec3::new(cx, 1.9, cz)) {
                                    cv.line(from, feet, mk.col.with_alpha(0.8), 2.0);
                                }
                            }
                        }
                    }
                }
            }
        }
    }
    if h.pick.on {
        draw_roster(cv, &h, &sim.m);
    }
    if let Some(la) = legend_at {
        let (w, fs) = (legend_w, 15.0f32);
        let mut y = la.y + 18.0;
        let x = la.x + 8.0;
        let hh = legend.len() as f32 * 22.0 + 10.0;
        cv.rect(la, Vec2::new(w + 8.0, hh), Color::srgba(0.0, 0.0, 0.0, 0.45));
        for (name, c, what, me) in &legend {
            cv.circle(Vec2::new(x + 6.0, y - 5.0), 5.0, *c);
            let line = if h.pick.on { format!("{name}: {what}") } else { name.clone() };
            cv.string(Vec2::new(x + 18.0, y), &line, Align::Left, -1.0, if *me { fs + 1.0 } else { fs }, Color::WHITE);
            y += 22.0;
        }
    }
    if h.pick.on {
        let at = hint_at.unwrap_or(Vec2::new(216.0, size.y - 115.0));
        let (x, y) = (at.x + 4.0, at.y);
        cv.string(Vec2::new(x, y + 17.0), hint, Align::Left, -1.0, 17.0, Color::srgb(1.0, 0.95, 0.6));
        cv.string(Vec2::new(x, y + 40.0), &status, Align::Left, -1.0, 17.0, Color::srgb(1.0, 0.95, 0.6));
        if !h.pick.note.is_empty() {
            cv.string(Vec2::new(x, y + 63.0), &h.pick.note, Align::Left, -1.0, 17.0, Color::srgb(1.0, 0.95, 0.6));
        }
    }
}

fn draw_roster(cv: &mut Canvas, h: &Human, m: &Match) {
    let mut lines = roster_lines(h, m);
    if lines.is_empty() {
        return;
    }
    lines.sort_by_key(|l| l.row.entry.team);
    let (fs, rh, head) = (13.0f32, 16.0f32, 20.0f32);
    let teams = lines.iter().map(|l| l.row.entry.team).collect::<std::collections::BTreeSet<_>>().len() as f32;
    let (w, x0) = (430.0f32, 18.0f32);
    let hh = 88.0 + teams * (head + 8.0) + lines.len() as f32 * rh + 22.0;
    let Some(at) = cv.place(Vec2::new(x0, 70.0), Vec2::new(w, hh)) else { return };
    cv.rect(at, Vec2::new(w, hh), Color::srgba(0.0, 0.0, 0.0, 0.72));
    let (cn, cq, cs, ct) = (at.x + 22.0, at.x + 74.0, at.x + 222.0, at.x + 340.0);
    let title = Color::srgb(1.0, 0.95, 0.6);
    let mut y = at.y + 26.0;
    cv.string(Vec2::new(at.x + 8.0, y), PICK_TITLE, Align::Left, -1.0, 22.0, title);
    y += 20.0;
    cv.string(Vec2::new(at.x + 8.0, y), PICK_SUB, Align::Left, -1.0, 12.0, Color::srgb(0.9, 0.9, 0.9));
    y += 22.0;
    cv.string(Vec2::new(at.x + 8.0, y), "Players", Align::Left, -1.0, 15.0, title);
    cv.string(Vec2::new(cq, y), "Quickness", Align::Left, -1.0, 13.0, title);
    cv.string(Vec2::new(cs, y), "Stamina", Align::Left, -1.0, 13.0, title);
    cv.string(Vec2::new(ct, y), "Taken by", Align::Left, -1.0, 13.0, title);
    y += 10.0;
    let mut team = -1;
    let mut hits = vec![];
    for l in &lines {
        let r = &l.row;
        if r.entry.team != team {
            team = r.entry.team;
            y += head + 4.0;
            cv.string(Vec2::new(at.x + 8.0, y - 2.0), &m.names[team as usize], Align::Left, -1.0, 14.0, Color::srgb(0.85, 0.9, 1.0));
            y += 4.0;
        }
        y += rh;
        hits.push((Vec2::new(at.x, y - 13.0), Vec2::new(w, rh), r.entry.clone()));
        let mut dx = at.x + 6.0;
        for x in h.pick.humans.iter().filter(|x| !x.follower()) {
            if x.pick.as_ref() == Some(&r.entry) || x.ring.as_ref() == Some(&r.entry) {
                cv.circle(Vec2::new(dx + 4.0, y - 5.0), 4.0, x.col);
                dx += 7.0;
            }
        }
        let wh = match r.entry.line {
            "o" => " O",
            "d" => " D",
            _ => "",
        };
        let ink = if l.greyed { Color::srgb(0.45, 0.45, 0.45) } else { Color::WHITE };
        if l.mine && !l.greyed {
            cv.rect(Vec2::new(at.x + 2.0, y - 13.0), Vec2::new(w - 4.0, rh), Color::srgba(1.0, 0.95, 0.6, 0.16));
        }
        cv.string(Vec2::new(cn, y), &format!("#{}{wh}", r.number), Align::Left, -1.0, fs, ink);
        for (x, v) in [(cq, r.quick), (cs, r.stamina)] {
            let n = vu_sim::qualities::bars(v);
            for k in 0..5 {
                let c = if l.greyed {
                    if k < n { Color::srgb(0.35, 0.4, 0.36) } else { Color::srgba(1.0, 1.0, 1.0, 0.08) }
                } else if k < n {
                    Color::srgb(0.45, 0.9, 0.55)
                } else {
                    Color::srgba(1.0, 1.0, 1.0, 0.18)
                };
                cv.rect(Vec2::new(x + k as f32 * 9.0, y - 10.0), Vec2::new(7.0, 10.0), c);
            }
            cv.string(Vec2::new(x + 50.0, y), vu_sim::qualities::words(v), Align::Left, -1.0, 12.0, if l.greyed { ink } else { Color::srgb(0.85, 0.85, 0.85) });
        }
        if let Some((name, col)) = &l.by {
            let t = if l.mine && !l.greyed { format!("{name} (you)") } else { name.clone() };
            cv.string(Vec2::new(ct, y), &t, Align::Left, 86.0, 12.0, *col);
        }
    }
    screen_rows(hits);
    y += 20.0;
    cv.string(Vec2::new(at.x + 8.0, y), "Bars: 3 of 5 is the average club player", Align::Left, -1.0, 12.0, Color::srgb(0.75, 0.75, 0.75));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_roster_shows_each_players_quickness_and_stamina() {
        crate::args::init(true);
        let mut m = Match::new(11, -1);
        crate::input::setup_match(&mut m);
        let rows = roster_rows(&m);
        assert_eq!(rows.len(), 28, "a match: both teams' O and D lines");
        assert!(rows.iter().any(|r| r.entry.line == "d" && (r.quick - 0.5).abs() > 0.02));
        assert!(rows.iter().any(|r| (r.stamina - 0.5).abs() > 0.05));
        assert!(rows.iter().all(|r| (0.0..=1.0).contains(&r.quick) && (0.0..=1.0).contains(&r.stamina)));
        let w = qualities_words(&rows[0]);
        assert!(w.starts_with("quickness ") && w.contains(", stamina "), "{w}");
        let p = m.teams[1][2];
        let r = rows.iter().find(|r| r.entry.team == 1 && r.entry.slot == 2 && r.entry.line != "d").unwrap();
        assert_eq!((r.quick, r.stamina), (m.pl[p].quick, m.pl[p].endurance));
    }

    #[test]
    fn the_lobbys_keyboard_and_pad_are_two_players() {
        let mut h = Human::new(crate::args::init(true));
        h.devices.push(crate::input::Dev { id: 0, name: "pad 0".into(), raw: Default::default(), entity: None });
        h.plan_pads = vec![0];
        h.plan_teams = vec![1];
        h.plan_names = vec!["dark".into()];
        h.plan_kb_team = Some(0);
        h.plan_kb_name = "light".into();
        h.s.local_groups = 0;
        assert!(h.kb_own_seat());
        h.pick_sync();
        let hs = &h.pick.humans;
        assert_eq!(hs.iter().map(|x| (x.src, x.lead, x.team, x.name.as_str())).collect::<Vec<_>>(), vec![("keys", "keys", None, "light"), ("pad1", "pad1", None, "dark")], "(PO 12-11: the lobby gives no team)");
        assert_eq!(h.pick.gp_index(0), Some(0), "the keys drive the first gamepad state");
        assert_eq!(h.pick.gp_index(1), Some(1), "the pad the second");
        assert_eq!(h.pick.leads(), 2);
        h.keyboard = true;
        h.note_device(&RawEv::Pad(PadEvent::Button { device: 0, index: 0, pressed: true }));
        assert!(!h.pad_live, "the pad is the other seat's: the keys stay live");
        let mut h = Human::new(crate::args::init(true));
        h.devices.push(crate::input::Dev { id: 0, name: "pad 0".into(), raw: Default::default(), entity: None });
        h.s.local_groups = 0;
        h.pick_sync();
        assert_eq!(h.pick.humans.iter().map(|x| (x.src, x.lead)).collect::<Vec<_>>(), vec![("pad1", "pad1"), ("keys", "pad1")]);
    }

    #[test]
    fn joiner_second_pad_sources() {
        for seat in 1..8i8 {
            assert_eq!(net_src2(seat), format!("net{seat}:p1"));
            assert_eq!(net_src_d(seat, 0), format!("net{seat}"));
            assert_eq!(net_src_d(seat, 1), format!("net{seat}:p1"));
            assert_eq!(net_pad_of(net_src(seat)), Some((seat, 0)));
            assert_eq!(net_pad_of(net_src2(seat)), Some((seat, 1)));
            assert_eq!(net_seat_of(net_src2(seat)), Some(seat));
        }
        for seat in [-1i8, 0, 8] {
            assert_eq!(net_src2(seat), "");
        }
        assert_eq!(net_pad_of("net8:p1"), None);
    }

    #[test]
    fn net_places_and_sources_map_both_ways() {
        for seat in 1..8i8 {
            let src = net_src(seat);
            assert_eq!(src, format!("net{seat}"));
            assert_eq!(net_seat_of(src), Some(seat));
        }
        for seat in [-1i8, 0, 8, 100] {
            assert_eq!(net_src(seat), "");
        }
        for src in ["", "net", "net0", "net8", "net-1", "net1:p2", "net1:p", "net1:p01", "net:p1", "pad1", "kb", "netx", "Net1"] {
            assert_eq!(net_seat_of(src), None, "{src}");
        }
    }

    #[test]
    fn feet_ring_in_each_humans_colour_follows_her_player() {
        let mut h = Human::new(crate::args::init(true));
        h.devices.push(crate::input::Dev { id: 0, name: "pad 0".into(), raw: Default::default(), entity: None });
        h.plan_pads = vec![0];
        h.plan_teams = vec![1];
        h.plan_names = vec!["Bob".into()];
        h.plan_colours = vec!["sky".into()];
        h.plan_kb_team = Some(0);
        h.plan_kb_name = "Ann".into();
        h.plan_kb_colour = "orange".into();
        h.pick_sync();
        let orange = (230, 159, 0);
        let sky = (86, 180, 233);
        assert_eq!(h.pick.humans.iter().map(|x| (x.name.as_str(), x.colour.as_str())).collect::<Vec<_>>(), vec![("Ann", "orange"), ("Bob", "sky")]);
        assert_eq!(h.pick.humans[0].col, Color::srgb_u8(230, 159, 0), "her pick marks in her colour too");
        let mut m = Match::new(1, -1);
        assert!(feet_marks(&h, &mut m).is_empty(), "nobody controls anybody yet");
        h.pick.on = true;
        h.pick.humans[0].pick = Some(Entry { team: 0, slot: 2, line: "both" });
        h.pick.humans[1].pick = Some(Entry { team: 1, slot: 4, line: "both" });
        let f = feet_marks(&h, &mut m);
        assert!(f.contains(&(m.teams[0][2], orange)) && f.contains(&(m.teams[1][4], sky)), "{f:?}");
        h.pick.humans[0].pick = Some(Entry { team: 0, slot: 5, line: "both" });
        let f = feet_marks(&h, &mut m);
        assert!(f.contains(&(m.teams[0][5], orange)) && !f.iter().any(|x| x.0 == m.teams[0][2]), "{f:?}");
        h.pick_start(&mut m);
        let seat = h.pick.humans[0].seat;
        assert!(seat >= 0);
        let p0 = m.seat_player(seat).unwrap();
        assert!(feet_marks(&h, &mut m).contains(&(p0, orange)));
        let p1 = m.seat_switch(seat, 1).unwrap();
        assert_ne!(p0, p1);
        let f = feet_marks(&h, &mut m);
        assert!(f.contains(&(p1, orange)) && !f.iter().any(|x| x.0 == p0), "{f:?}");
        assert!(f.iter().any(|x| x.1 == sky), "Bob's ring is still on his player");
        h.pick.humans[1].colour.clear();
        let f = feet_marks(&h, &mut m);
        assert_eq!(f.len(), 2, "{f:?}");
        assert!(f.iter().all(|x| x.0 == p1 || x.1 != orange), "{f:?}");
        h.pick.humans[1].colour = "orange".into();
        let f = feet_marks(&h, &mut m);
        assert!(f.contains(&(p1, orange)) && f.iter().any(|x| x.0 != p1 && x.1 == (213, 94, 0)), "{f:?}");
    }

    fn three_humans(colours: [&str; 3]) -> Human {
        let mut h = Human::new(crate::args::init(true));
        let ph = |src: &'static str, name: &str, colour: &str, e: Entry| PickHuman {
            src,
            name: name.into(),
            lead: src,
            ring: Some(e.clone()),
            pick: Some(e),
            seat: -1,
            colour: colour.into(),
            ..Default::default()
        };
        h.pick.humans = vec![
            ph("pad1", "Ann", colours[0], Entry { team: 0, slot: 3, line: "both" }),
            ph("pad2", "Bo", colours[1], Entry { team: 0, slot: 5, line: "both" }),
            ph("net1", "Cy", colours[2], Entry { team: 1, slot: 2, line: "both" }),
        ];
        h.pick.on = true;
        h
    }

    #[test]
    fn three_humans_rings_on_every_computer_alike() {
        use crate::control_ring::pattern_of;
        let mut m = Match::new(1, 0);
        let mut h = three_humans(["orange", "sky", "green"]);
        h.pick_start(&mut m);
        assert!(m.multi());
        let host = feet_marks(&h, &mut m);
        let rgb = |k: &str| iq_sgwplay::seats::colour_rgb(k).unwrap();
        let want: Vec<(usize, (u8, u8, u8))> = vec![(m.teams[0][3], rgb("orange")), (m.teams[0][5], rgb("sky")), (m.teams[1][2], rgb("green"))];
        assert_eq!(host, want);
        let snap = vu_net::snapshot::Snapshot { feet: host.iter().map(|&(p, c)| (p as u8, [c.0, c.1, c.2])).collect(), ..Default::default() };
        let got = vu_net::snapshot::Snapshot::decode(&snap.encode()).expect("decodes");
        let joiner: Vec<(usize, (u8, u8, u8))> = got.feet.iter().map(|&(p, c)| (p as usize, (c[0], c[1], c[2]))).collect();
        assert_eq!(joiner, host, "the same rings on the joined computer");
        let pats = |f: &[(usize, (u8, u8, u8))]| f.iter().map(|x| pattern_of(x.1)).collect::<Vec<_>>();
        assert_eq!(pats(&joiner), pats(&host));
        let mut ps = pats(&host);
        ps.dedup();
        assert_eq!(ps.len(), 3, "three patterns: the rings differ in more than colour");
        let mut m = Match::new(1, 0);
        let mut h = three_humans(["green", "sky", "green"]);
        h.pick_start(&mut m);
        let f = feet_marks(&h, &mut m);
        assert_eq!(f[0].1, rgb("green"));
        assert!(f[2].1 != rgb("green") && f[2].1 != rgb("sky"), "{f:?}");
        let snap = vu_net::snapshot::Snapshot { feet: f.iter().map(|&(p, c)| (p as u8, [c.0, c.1, c.2])).collect(), ..Default::default() };
        let got = vu_net::snapshot::Snapshot::decode(&snap.encode()).unwrap();
        assert_eq!(got.feet.iter().map(|&(p, c)| (p as usize, (c[0], c[1], c[2]))).collect::<Vec<_>>(), f);
    }

    #[test]
    fn the_single_players_ring_follows_her_control() {
        let mut h = Human::new(crate::args::init(true));
        h.here_players = vec![("Ann".into(), "pink".into(), 0)];
        h.pick_sync();
        let pink = iq_sgwplay::seats::colour_rgb("pink").unwrap();
        let mut m = Match::new(1, 0);
        assert!(!m.multi() && m.human_team == 0);
        m.offence = 1;
        m.holder = Some(m.teams[1][0]);
        m.human = Some(m.teams[0][4]);
        assert_eq!(feet_marks(&h, &mut m), vec![(m.teams[0][4], pink)]);
        m.human = Some(m.teams[0][1]);
        assert_eq!(feet_marks(&h, &mut m), vec![(m.teams[0][1], pink)]);
        m.offence = 0;
        m.human = None;
        m.holder = Some(m.teams[0][2]);
        assert_eq!(feet_marks(&h, &mut m), vec![(m.teams[0][2], pink)]);
        m.holder = None;
        m.phase = Phase::FLIGHT;
        m.is_pull = false;
        m.receiver = Some(m.teams[0][6]);
        assert_eq!(feet_marks(&h, &mut m), vec![(m.teams[0][6], pink)]);
    }

    #[test]
    fn two_pads_two_rings() {
        let mut h = Human::new(crate::args::init(true));
        h.here_players = vec![("Ann".into(), "sky".into(), 0), ("Bo".into(), "yellow".into(), 1)];
        let ph = |src: &'static str, colour: &str| PickHuman { src, lead: src, seat: -1, colour: colour.into(), ..Default::default() };
        h.pick.humans = vec![ph("pad1", "sky"), ph("pad2", "yellow")];
        let mut m = Match::new(1, 0);
        m.human_team2 = 1;
        assert!(m.two_players());
        m.offence = 0;
        m.holder = Some(m.teams[0][2]);
        m.human = Some(m.teams[1][3]);
        let f = feet_marks(&h, &mut m);
        let c = |k: &str| iq_sgwplay::seats::colour_rgb(k).unwrap();
        assert_eq!(f, vec![(m.teams[0][2], c("sky")), (m.teams[1][3], c("yellow"))]);
        h.pick.humans[1].colour = "sky".into();
        let f = feet_marks(&h, &mut m);
        assert_eq!(f[0].1, c("sky"));
        assert!(crate::control_ring::delta_e(f[0].1, f[1].1) >= crate::control_ring::CLASH_DE, "{f:?}");
    }

    #[test]
    fn pickables_and_taking() {
        let mut m = Match::new(1, -1);
        assert_eq!(mode(&m), "match");
        assert_eq!(pickables(&m).len(), 28);
        assert_eq!(pickables(&m).iter().filter(|e| e.line == "d").count(), 14);
        let d = Entry { team: 1, slot: 0, line: "d" };
        let b = crate::cues::bench_spot(1, 0);
        assert_eq!((pos(&m, &d).x, pos(&m, &d).z), (b.x, b.z));
        assert!((pos(&m, &d).x - 8.0).abs() <= 0.4);
        let o = Entry { team: 0, slot: 3, line: "o" };
        assert_eq!(pos(&m, &o), m.pl[m.teams[0][3]].pos);
        assert_eq!(text(&mut m, &None), "watching");
        assert!(text(&mut m, &Some(o.clone())).ends_with(" O line"));
        let h = |pick: Option<Entry>, lead: &'static str| PickHuman { src: "pad1", name: "x".into(), lead, pick, ring: None, seat: -1, flick: false, col: Color::WHITE, team: None, colour: String::new() };
        let hs = vec![h(None, "pad1"), h(Some(o.clone()), "pad1")];
        assert!(taken(&hs, &o, 0));
        assert!(!taken(&hs, &o, 1));
        let hs = vec![h(None, "pad1"), h(Some(o.clone()), "pad2")];
        assert!(!taken(&hs, &o, 0));
        let first = nearest(&m, GV3::ZERO, 1e9, &[], None);
        let hs = vec![h(None, "pad1"), h(first.clone(), "pad1")];
        assert_ne!(nearest(&m, GV3::ZERO, 1e9, &hs, Some(0)), first);
        for t in [0i64, 1] {
            let mut me = h(None, "pad1");
            me.team = Some(t);
            let hs = vec![me];
            assert!(pickables(&m).iter().all(|e| !taken(&hs, e, 0)));
        }
        let hs = vec![h(None, "pad1")];
        assert!(pickables(&m).iter().all(|e| !taken(&hs, e, 0)));
    }
}
