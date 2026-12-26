// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use std::time::Instant;

use serde_json::{json, Map, Value};

use crate::proto::{FormRow, Kind, ScreenData};
use crate::tables::{self, Zone};

#[derive(Debug, Clone, PartialEq)]
pub enum Outcome {
    Ok(&'static str),
    Cancel,
}

#[derive(Debug, Clone, PartialEq)]
pub enum Cur {
    Msg(usize),
    Row(usize),
    Btn(usize),
}

#[derive(Debug, Clone, PartialEq, Default)]
pub struct Row {
    pub cols: [String; 5],
    pub header: bool,
    pub selected: bool,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Btn {
    pub id: &'static str,
    pub pre: &'static str,
    pub mn: &'static str,
    pub post: &'static str,
    pub outcome: Outcome,
}

impl Btn {
    pub fn label(&self) -> String {
        format!("{}{}{}", self.pre, self.mn, self.post)
    }
}

#[derive(Debug, Clone, PartialEq)]
pub enum Item {
    Title(String),
    Row(FormRow),
}

pub const WHEEL_ROW_PX: f32 = 20.0;

pub struct State {
    pub pad_hints: bool,
    pub data: ScreenData,
    pub cur: Cur,
    pub selected: usize,
    pub seat: usize,
    pub first: usize,
    pub visible: usize,
    pub body_scroll: f32,
    pub body_page: f32,
    pub body_max: f32,
    pub card_open: bool,
    pub note: String,
    pub outcome: Option<Outcome>,
    pub zoom: Option<i32>,
    pub form: Vec<Item>,
    pub row: usize,
    pub opened: Instant,
    pub shown_left: i64,
    pub view: tables::View,
    pub win_w: i32,
    pub events: Vec<Value>,
    pub free_view: bool,
    pub wheel_acc: f32,
    pub confirm: Option<(String, i64)>,
    pub edit_old: Option<(usize, String)>,
}

impl State {
    pub fn primary_first(&mut self) {
        if std::env::var("BOB_SCREENS_DIRECTIVES_ON_ROW").as_deref() == Ok("1") {
            return;
        }
        if matches!(&self.data, ScreenData::Directives(d) if d.commander && !d.live && d.name != "msgbox") {
            self.cur = Cur::Btn(0);
        }
    }

    pub fn new(data: ScreenData) -> State {
        let selected = match &data {
            ScreenData::EndDay(e) => e.selected,
            ScreenData::Briefing(b) => b.selected,
            _ => 0,
        };
        let seat = if let ScreenData::Briefing(b) = &data { b.seat } else { 0 };
        let form = form_of(&data);
        let editable = match &data {
            ScreenData::Directives(d) => d.commander,
            ScreenData::Intercept(_) => true,
            _ => false,
        };
        let row = form.iter().position(|i| matches!(i, Item::Row(r) if r.editable() || !editable)).unwrap_or(0);
        let mut st = State { pad_hints: false, data, cur: Cur::Btn(0), selected, seat, first: 0, visible: 8, body_scroll: 0.0, body_page: 200.0, body_max: 0.0, card_open: false, note: String::new(), outcome: None, zoom: None, form, row, opened: Instant::now(), shown_left: 0, view: tables::View::default(), win_w: 1200, events: vec![], free_view: false, wheel_acc: 0.0, confirm: None, edit_old: None };
        if let ScreenData::Table(t) = &st.data {
            let mut v = tables::View::default();
            t.keep_view(t, &mut v);
            st.view = v;
            if matches!(st.data, ScreenData::Table(ref t) if t.cur_tab().rows.is_empty()) {
                st.view.zone = Zone::Header;
            }
        }
        if matches!(&st.data, ScreenData::Directives(d) if d.live) {
            st.cur = Cur::Row(st.row);
        }
        st.shown_left = st.left(st.opened);
        if matches!(&st.data, ScreenData::Directives(d) if d.commander) {
            st.cur = Cur::Row(st.row);
        }
        if let ScreenData::Directives(d) = &st.data {
            if d.name == "msgbox" && !d.labels.is_empty() {
                st.cur = Cur::Btn(d.labels.iter().position(|(k, _)| *k == d.default).unwrap_or(d.labels.len() - 1));
            }
        }
        if matches!(&st.data, ScreenData::Directives(d) if d.name == "flight") {
            st.cur = Cur::Btn(0);
        }
        if matches!(&st.data, ScreenData::Briefing(_)) {
            st.cur = Cur::Msg(st.selected);
        }
        if let ScreenData::Directives(d) = &st.data {
            if d.name == "pageform" {
                if let Some(i) = d.labels.iter().position(|(k, _)| *k == d.default) {
                    st.cur = Cur::Btn(i);
                } else if !st.form.iter().any(|i| matches!(i, Item::Row(r) if r.editable())) {
                    st.cur = Cur::Btn(0);
                }
            }
        }
        if matches!(&st.data, ScreenData::Thumbnail(_)) {
            st.cur = Cur::Btn(0);
        }
        st
    }

    pub fn has_form(&self) -> bool {
        matches!(self.data, ScreenData::Directives(_) | ScreenData::Intercept(_))
    }

    pub fn is_editable_form(&self) -> bool {
        match &self.data {
            ScreenData::Directives(d) => d.commander,
            ScreenData::Intercept(_) => true,
            _ => false,
        }
    }

    fn side_name(side: &str) -> &'static str {
        if side == "raf" { "RAF" } else { "Luftwaffe" }
    }

    pub fn heading(&self) -> String {
        match &self.data {
            ScreenData::Table(t) => format!("Combat Flight Sim 1940: {}", if t.title.is_empty() { "map" } else { t.title.as_str() }),
            ScreenData::EndDay(_) => "Combat Flight Sim 1940: end of the day".into(),
            ScreenData::Orders(_) => "Combat Flight Sim 1940: today's orders".into(),
            ScreenData::Debrief(_) => "Combat Flight Sim 1940: mission debrief".into(),
            ScreenData::Directives(d) => format!("Combat Flight Sim 1940: {}", if d.title.is_empty() { if d.live { "squadron" } else { "directives" } } else { d.title.as_str() }),
            ScreenData::Intercept(_) => "Combat Flight Sim 1940: intercept offered".into(),
            ScreenData::PlanResults(p) => format!("Combat Flight Sim 1940: {}", if p.title.is_empty() { "the plan" } else { p.title.as_str() }),
            ScreenData::Briefing(_) => "Combat Flight Sim 1940: briefing".into(),
            ScreenData::Thumbnail(t) => format!("Combat Flight Sim 1940: {}", if t.title.is_empty() { "map overview" } else { t.title.as_str() }),
        }
    }

    pub fn sub(&self) -> String {
        let side = State::side_name;
        match &self.data {
            ScreenData::Table(t) => {
                let n = t.cur_tab().rows.len();
                let mut v = vec![];
                if !t.date.is_empty() {
                    v.push(t.date.clone());
                }
                v.push(side(&t.side).to_string());
                v.push(format!("{n} {}", if n == 1 { "row" } else { "rows" }));
                v.join("   ")
            }
            ScreenData::EndDay(e) => format!("{}, {}{}", e.date, side(&e.side), if e.is_final { ", the last day" } else { "" }),
            ScreenData::Orders(o) => {
                let mut v = vec![if o.time.is_empty() { o.date.clone() } else { format!("{}, {}", o.date, o.time) }, side(&o.side).to_string()];
                if !o.phase.is_empty() {
                    v.push(format!("{} campaign", o.phase));
                }
                if !o.pilot.is_empty() {
                    v.push(format!("Pilot: {}", o.pilot));
                }
                v.join("   ")
            }
            ScreenData::Debrief(d) => {
                let mut v = vec![side(&d.side).to_string()];
                if !d.date.is_empty() {
                    v.insert(0, d.date.clone());
                }
                v.join("   ")
            }
            ScreenData::Directives(d) => {
                let mut v = vec![];
                if !d.date.is_empty() {
                    v.push(d.date.clone());
                }
                v.push(side(&d.side).to_string());
                v.push(if d.name == "msgbox" { "The game asks".into() } else if d.name == "flight" { "Clicked on the map".into() } else if d.live && d.name != "squadrondetails" { "Changes apply at once".into() } else if d.live { if d.commander { "You can change the orders".into() } else { "Read only".into() } } else if d.commander { "Commander: you decide".into() } else { "Pilot: read only".into() });
                v.join("   ")
            }
            ScreenData::PlanResults(p) => {
                let mut v = vec![];
                if !p.date.is_empty() {
                    v.push(p.date.clone());
                }
                v.push(side(&p.side).to_string());
                v.push(format!("{} planned", p.rows.len()));
                v.join("   ")
            }
            ScreenData::Briefing(b) => {
                let mut v = vec![];
                if !b.date.is_empty() {
                    v.push(b.date.clone());
                }
                v.push(side(&b.side).to_string());
                v.push(format!("Unit {} of {}", self.selected + 1, b.units.len()));
                v.join("   ")
            }
            ScreenData::Thumbnail(t) => {
                let mut v = vec![];
                if !t.date.is_empty() {
                    v.push(t.date.clone());
                }
                v.push(side(&t.side).to_string());
                v.push("The red box is the map window".into());
                v.join("   ")
            }
            ScreenData::Intercept(i) => {
                let mut v = vec!["RAF".to_string()];
                if !i.raid.is_empty() {
                    v.push(format!("Raid {}", i.raid));
                }
                v.push(format!("Offer {} of {}", i.n, i.of));
                v.join("   ")
            }
        }
    }

    pub fn left(&self, now: Instant) -> i64 {
        match &self.data {
            ScreenData::Intercept(i) => (i.countdown - now.saturating_duration_since(self.opened).as_secs() as i64).max(0),
            _ => 0,
        }
    }

    pub fn tick(&mut self, now: Instant) -> bool {
        let l = self.left(now);
        let c = l != self.shown_left;
        self.shown_left = l;
        c && matches!(self.data, ScreenData::Intercept(_))
    }

    pub fn info(&self) -> String {
        if !self.note.is_empty() {
            return self.note.clone();
        }
        match &self.data {
            ScreenData::Table(t) => self.t_info(t),
            ScreenData::Orders(o) if !o.note.is_empty() => o.note.clone(),
            ScreenData::Orders(o) if o.raids.is_empty() => "No flights are planned for your side yet.".into(),
            ScreenData::Orders(_) => "These are today's flights for your side. The game plans them; OK shows the map.".into(),
            ScreenData::EndDay(e) => format!("Message {} of {}", self.selected + 1, e.messages.len()),
            ScreenData::Debrief(d) if d.campaign && !d.note.is_empty() => format!("{} OK goes back to the map.", d.note),
            ScreenData::Debrief(d) if d.campaign && d.analyse => "OK goes back to the map. Analyse this fight opens the Replay Lab window with an analysis of the flight.".into(),
            ScreenData::Debrief(d) if d.campaign => "OK goes back to the map.".into(),
            ScreenData::Debrief(d) if d.analyse && d.note.is_empty() && !d.unit.is_empty() => "OK goes back to the launcher. Analyse this fight opens the Replay Lab window with an analysis of the flight; Save replay keeps it (the launcher's Replay list).".into(),
            ScreenData::Debrief(d) if !d.note.is_empty() => format!("{} OK goes back to the launcher.", d.note),
            ScreenData::Debrief(d) if d.unit.is_empty() && d.enemy_count.is_empty() => format!("No combat report was filed for this flight. OK goes back to the launcher.{}", if d.replay { " The replay can still be viewed or saved." } else { "" }),
            ScreenData::Debrief(d) if d.view => "OK goes back to the launcher. View replay plays this flight again; Save replay keeps it (the launcher's Replay list).".into(),
            ScreenData::Debrief(d) if d.replay => "OK goes back to the launcher. Save replay keeps this flight (the launcher's Replay list).".into(),
            ScreenData::Debrief(_) => "OK goes back to the launcher.".into(),
            ScreenData::PlanResults(p) => {
                let n = p.rows.len();
                let shown = if n > self.visible { format!("   [rows {}-{} of {}; Up and Down scroll]", self.first + 1, (self.first + self.visible).min(n), n) } else { String::new() };
                if p.intro.is_empty() {
                    format!("{n} planned{shown}")
                } else {
                    format!("{}{}", p.intro, shown)
                }
            }
            ScreenData::Briefing(b) => {
                let slots = b.units[self.selected.min(b.units.len() - 1)].slots.len();
                if slots == 0 { "This unit has no pilot slots to choose. Fly uses the unit as it is.".into() } else { format!("Your seat: {} of {}. Left and right choose it; Fly takes you there.", self.seat + 1, slots) }
            }
            ScreenData::Directives(_) if self.edit_old.is_some() => {
                "Typing: the keys type; Up and Down change the letter, Left and Right move; Enter or A done, Esc or B cancels.".into()
            }
            ScreenData::Directives(d) => {
                if let Cur::Row(i) = self.cur {
                    if let Some(Item::Row(r)) = self.form.get(i) {
                        if !r.note.is_empty() {
                            return r.note.clone();
                        }
                    }
                }
                let rows: Vec<usize> = (0..self.form.len()).filter(|i| self.form_row(*i).is_some_and(|r| r.editable() || !d.commander)).collect();
                let at = match self.cur {
                    Cur::Row(i) => rows.iter().position(|r| *r == i).map(|p| format!("   [row {} of {}]", p + 1, rows.len())),
                    _ => None,
                };
                format!("{}{}", d.intro, at.unwrap_or_default())
            }
            ScreenData::Intercept(_) => format!("About {} seconds are left; the game accepts the offer when they run out.", self.shown_left),
            ScreenData::Thumbnail(t) if !t.intro.is_empty() => t.intro.clone(),
            ScreenData::Thumbnail(_) => "Click the picture, or use the arrows, to move the map there.".into(),
        }
    }

    pub fn count(&self) -> usize {
        match &self.data {
            ScreenData::Table(t) => t.cur_tab().rows.len(),
            ScreenData::EndDay(e) => e.messages.len(),
            ScreenData::Orders(o) => o.raids.len(),
            ScreenData::PlanResults(p) => p.rows.len(),
            ScreenData::Briefing(b) => b.units.len(),
            ScreenData::Debrief(_) => self.debrief_rows().len(),
            ScreenData::Directives(_) | ScreenData::Intercept(_) => self.form.len(),
            ScreenData::Thumbnail(_) => 0,
        }
    }

    pub fn has_list(&self) -> bool {
        matches!(self.data, ScreenData::EndDay(_) | ScreenData::Briefing(_))
    }

    pub fn scrolls(&self) -> bool {
        matches!(self.data, ScreenData::PlanResults(_) | ScreenData::Orders(_) | ScreenData::Debrief(_))
    }

    fn debrief_rows(&self) -> Vec<[String; 2]> {
        let ScreenData::Debrief(d) = &self.data else { return vec![] };
        let r = |a: &str, b: &str| [a.to_string(), b.to_string()];
        let unit = if d.side == "lw" { "Gruppe" } else { "Squadron" };
        let mut v = vec![r(unit, &d.unit)];
        let opt = |v: &mut Vec<[String; 2]>, a: &str, b: &str| {
            if !b.is_empty() {
                v.push(r(a, b));
            }
        };
        opt(&mut v, "Aircraft", &d.log_aircraft);
        opt(&mut v, "Duty", &d.log_duty);
        v.extend([r("Enemy aircraft seen", &d.enemy_count), r("Enemy types", &d.enemy_type), r("Enemy casualties (yours/all)", &d.enemy_formation), r("Time of attack", &d.attack_time), r("Place of attack", &d.attack_place), r("Height of enemy", &d.attack_height)]);
        if d.log_hour != d.attack_time {
            opt(&mut v, if d.attack_time.is_empty() { "Take-off time" } else { "Log Book time" }, &d.log_hour);
        }
        opt(&mut v, "Claims", &d.log_claims);
        v.extend([r("Our aircraft lost", &d.lost_aircraft), r("Our pilots lost", &d.lost_pilots)]);
        opt(&mut v, "Remarks", &d.log_remarks);
        opt(&mut v, "General report", &d.diary);
        v
    }

    pub fn header(&self) -> Option<[String; 5]> {
        match &self.data {
            ScreenData::Orders(_) => Some(["Raid".into(), "Aircraft".into(), "Target".into(), "Time over".into(), "Status".into()]),
            ScreenData::PlanResults(p) if p.rows.is_empty() => None,
            ScreenData::PlanResults(p) => {
                let mut h: [String; 5] = Default::default();
                for (i, c) in p.columns.iter().take(5).enumerate() {
                    h[i] = c.clone();
                }
                Some(h)
            }
            _ => None,
        }
    }

    pub fn form_row(&self, i: usize) -> Option<&FormRow> {
        match self.form.get(i) {
            Some(Item::Row(r)) => Some(r),
            _ => None,
        }
    }

    fn form_text(&self, i: usize, r: &FormRow) -> String {
        let t = if matches!(r.kind, Kind::Info { .. }) && r.key == "left" { format!("{} s", self.left(Instant::now())) } else { r.text() };
        if matches!(r.kind, Kind::Text { caret: None, .. }) && r.editable() && self.cur == Cur::Row(i) { format!("{t}   ({}: type)", if self.pad_hints { "A" } else { "Enter" }) }
        else if matches!(r.kind, Kind::Text { .. }) { t }
        else if r.editable() && self.cur == Cur::Row(i) { format!("<  {t}  >") } else { t }
    }

    pub fn data_rows(&self) -> Vec<Row> {
        match &self.data {
            ScreenData::Table(_) | ScreenData::Thumbnail(_) => vec![],
            ScreenData::EndDay(e) => e.messages.iter().enumerate().map(|(i, m)| Row { cols: [m.date.clone(), m.title.clone(), String::new(), String::new(), String::new()], header: false, selected: i == self.selected }).collect(),
            ScreenData::Orders(o) => o.raids.iter().map(|r| Row { cols: [r.id.clone(), r.size.to_string(), r.target.clone(), r.time.clone(), r.status.clone()], header: false, selected: false }).collect(),
            ScreenData::PlanResults(p) if p.rows.is_empty() => vec![Row { cols: [if p.note.is_empty() { "Nothing was planned.".to_string() } else { p.note.clone() }, String::new(), String::new(), String::new(), String::new()], header: false, selected: false }],
            ScreenData::PlanResults(p) => p.rows.iter().map(|r| {
                let mut cols: [String; 5] = Default::default();
                for (i, c) in r.iter().take(5).enumerate() {
                    cols[i] = c.clone();
                }
                Row { cols, header: false, selected: false }
            }).collect(),
            ScreenData::Briefing(b) => b.units.iter().enumerate().map(|(i, u)| {
                let more = [u.aircraft.as_str(), u.duty.as_str(), u.callsign.as_str()].iter().filter(|x| !x.is_empty()).cloned().collect::<Vec<_>>().join("  -  ");
                Row { cols: [u.unit.clone(), more, String::new(), String::new(), String::new()], header: false, selected: i == self.selected }
            }).collect(),
            ScreenData::Debrief(_) => self.debrief_rows().into_iter().map(|[a, b]| Row { cols: [a, b, String::new(), String::new(), String::new()], header: false, selected: false }).collect(),
            ScreenData::Directives(_) | ScreenData::Intercept(_) => self
                .form
                .iter()
                .enumerate()
                .map(|(i, it)| match it {
                    Item::Title(t) => Row { cols: [t.clone(), String::new(), String::new(), String::new(), String::new()], header: true, selected: false },
                    Item::Row(r) => Row { cols: [r.label.clone(), self.form_text(i, r), String::new(), String::new(), String::new()], header: false, selected: self.cur == Cur::Row(i) },
                })
                .collect(),
        }
    }

    pub fn body(&self) -> Option<(String, String)> {
        match &self.data {
            ScreenData::Table(t) => self.t_body(t),
            ScreenData::Intercept(i) => Some((if i.raid.is_empty() { "Raid offered".into() } else { format!("Raid {}", i.raid) }, i.text.clone())),
            ScreenData::Briefing(b) => {
                let u = b.units.get(self.selected)?;
                let mut t = String::new();
                if !b.mission_title.is_empty() || !b.mission_text.is_empty() {
                    t += &format!("{}\n{}\n\n", if b.mission_title.is_empty() { "Mission" } else { b.mission_title.as_str() }, b.mission_text);
                }
                for (k, v) in [("Aircraft", &u.aircraft), ("Duty", &u.duty), ("Callsign", &u.callsign)] {
                    if !v.is_empty() {
                        t += &format!("{k}: {v}\n");
                    }
                }
                t += "\nPilots\n";
                if u.slots.is_empty() {
                    t += "No pilot slots.\n";
                }
                for (i, n) in u.slots.iter().enumerate() {
                    t += &format!("{}  {}. {}{}\n", if i == self.seat { ">" } else { " " }, i + 1, n, if i == self.seat { "   <- your seat" } else { "" });
                }
                Some((u.unit.clone(), t))
            }
            ScreenData::EndDay(e) => e.messages.get(self.selected).map(|m| (if m.date.is_empty() { m.title.clone() } else { format!("{}: {}", m.date, m.title) }, m.body.clone())),
            _ => None,
        }
    }

    pub fn buttons(&self) -> Vec<Btn> {
        let mut v: Vec<Btn> = self.buttons_all().into_iter().filter(|b| b.id != "own").collect();
        if matches!(&self.data, ScreenData::Briefing(b) if b.ret) {
            v.push(Btn { id: "return", pre: "", mn: "R", post: "eturn to player", outcome: Outcome::Ok("return") });
        }
        if let ScreenData::Debrief(d) = &self.data {
            if d.report {
                v.push(Btn { id: "report", pre: "General ", mn: "r", post: "eport", outcome: Outcome::Ok("report") });
            }
            if d.diarytab {
                v.push(Btn { id: "diary", pre: "", mn: "D", post: "iary", outcome: Outcome::Ok("diary") });
            }
        }
        v
    }

    fn buttons_all(&self) -> Vec<Btn> {
        let own = Btn { id: "own", pre: "", mn: "G", post: "ame's own screen", outcome: Outcome::Cancel };
        let ok = |a: &'static str| Btn { id: "ok", pre: "", mn: "O", post: "K", outcome: Outcome::Ok(a) };
        let analyse = Btn { id: "analyse", pre: "", mn: "A", post: "nalyse this fight", outcome: Outcome::Ok("analyse") };
        match &self.data {
            ScreenData::Table(t) => self.t_buttons(t),
            ScreenData::Thumbnail(_) => vec![Btn { id: "close", pre: "", mn: "C", post: "lose", outcome: Outcome::Ok("close") }],
            ScreenData::Directives(d) if d.name == "pageform" => {
                let mut v = msgbox_buttons(&d.labels, &['C']);
                v.push(Btn { id: "close", pre: "", mn: "C", post: "lose", outcome: Outcome::Ok("close") });
                v
            }
            ScreenData::Directives(d) if d.live => {
                let mut v: Vec<Btn> = d.buttons.iter().filter_map(|k| screen_btn_on(&d.name, k)).collect();
                v.push(Btn { id: "close", pre: "", mn: "C", post: "lose", outcome: Outcome::Ok("close") });
                v
            }
            ScreenData::Debrief(d) if d.replay && !d.campaign => {
                let mut v = vec![ok("ok")];
                if d.view {
                    v.push(Btn { id: "viewreplay", pre: "", mn: "V", post: "iew replay", outcome: Outcome::Ok("viewreplay") });
                }
                v.push(Btn { id: "savereplay", pre: "", mn: "S", post: "ave replay", outcome: Outcome::Ok("savereplay") });
                if d.analyse {
                    v.push(analyse);
                }
                v.push(own);
                v
            }
            ScreenData::Debrief(d) if d.analyse => vec![ok(if d.campaign { "map" } else { "ok" }), analyse, own],
            ScreenData::Debrief(d) => vec![ok(if d.campaign { "map" } else { "ok" }), own],
            ScreenData::PlanResults(_) => vec![ok("ok"), Btn { id: "back", pre: "", mn: "B", post: "ack to the directives", outcome: Outcome::Ok("back") }, own],
            ScreenData::Briefing(_) => vec![
                Btn { id: "ok", pre: "", mn: "F", post: "ly", outcome: Outcome::Ok("fly") },
                Btn { id: "config", pre: "", mn: "S", post: "im Config", outcome: Outcome::Ok("config") },
                Btn { id: "back", pre: "", mn: "B", post: "ack", outcome: Outcome::Ok("back") },
                own,
            ],
            ScreenData::Directives(d) if d.name == "msgbox" => {
                let mut v = msgbox_buttons(&d.labels, &['G']);
                v.push(own);
                v
            }
            ScreenData::Directives(d) if d.commander => vec![
                Btn { id: "ok", pre: "", mn: "I", post: "ssue the directives", outcome: Outcome::Ok("accept") },
                Btn { id: "back", pre: "", mn: "B", post: "ack", outcome: Outcome::Ok("back") },
                own,
            ],
            ScreenData::Directives(_) => vec![ok("ok"), own],
            ScreenData::Intercept(_) => vec![
                Btn { id: "ok", pre: "", mn: "I", post: "ntercept", outcome: Outcome::Ok("ok") },
                Btn { id: "fly", pre: "", mn: "F", post: "ly it", outcome: Outcome::Ok("fly") },
                Btn { id: "task", pre: "", mn: "T", post: "ask", outcome: Outcome::Ok("task") },
                Btn { id: "decline", pre: "", mn: "D", post: "ecline", outcome: Outcome::Ok("decline") },
                own,
            ],
            _ => vec![ok("continue"), own],
        }
    }

    pub fn reply_extra(&self) -> Map<String, Value> {
        let mut m = Map::new();
        match &self.data {
            ScreenData::Directives(d) if d.commander && self.outcome == Some(Outcome::Ok("accept")) => {
                let settings: Map<String, Value> = self.form.iter().filter_map(|i| if let Item::Row(r) = i { Some(r) } else { None }).filter(|r| r.editable()).filter_map(|r| r.json().map(|v| (r.key.clone(), v))).collect();
                let _ = d;
                m.insert("settings".into(), Value::Object(settings));
            }
            ScreenData::Briefing(_) => {
                m.insert("unit".into(), json!(self.selected));
                m.insert("seat".into(), json!(self.seat));
            }
            ScreenData::Intercept(_) => {
                let v = self.form.iter().find_map(|i| match i {
                    Item::Row(FormRow { key, kind: Kind::Bool { value }, .. }) if key == "dontshow" => Some(*value),
                    _ => None,
                });
                m.insert("dontshow".into(), json!(v.unwrap_or(false)));
            }
            _ => {}
        }
        m
    }

    pub fn wheel(&mut self, dy: f32) -> bool {
        self.wheel_acc -= dy;
        let steps = (self.wheel_acc / WHEEL_ROW_PX).trunc();
        self.wheel_acc -= steps * WHEEL_ROW_PX;
        if steps == 0.0 {
            return false;
        }
        let max = self.count().saturating_sub(self.visible) as i64;
        let first = (self.first as i64 + steps as i64).clamp(0, max) as usize;
        let moved = first != self.first;
        self.first = first;
        self.free_view = true;
        moved
    }

    pub fn wheel_body(&mut self, dy: f32) {
        let m = self.body_max;
        self.scroll(if dy > 0.0 { -1 } else { 1 }, dy.abs().min(240.0), m);
    }

    pub fn fit(&mut self, visible: usize) {
        self.visible = visible.max(1);
        if self.free_view {
            let n = self.count();
            self.first = self.first.min(n.saturating_sub(self.visible));
            return;
        }
        if matches!(self.data, ScreenData::Table(_)) {
            return self.t_fit();
        }
        let n = self.count();
        if self.selected >= n.max(1) {
            self.selected = n.saturating_sub(1);
        }
        let focus = if self.has_list() {
            Some((self.selected, self.selected))
        } else if self.has_form() {
            let i = match self.cur {
                Cur::Row(i) => i,
                _ => self.row,
            };
            Some((if i > 0 && matches!(self.form.get(i - 1), Some(Item::Title(_))) { i - 1 } else { i }, i))
        } else {
            None
        };
        if let Some((up, down)) = focus {
            if up < self.first {
                self.first = up;
            } else if down >= self.first + self.visible {
                self.first = down + 1 - self.visible;
            }
        }
        self.first = self.first.min(n.saturating_sub(self.visible));
    }

    pub fn point_id(&self) -> String {
        if matches!(self.data, ScreenData::Table(_)) {
            return self.t_point();
        }
        if matches!(self.data, ScreenData::Thumbnail(_)) {
            return THUMB.into();
        }
        match self.cur {
            Cur::Msg(i) => format!("msg:{i}"),
            Cur::Row(i) => format!("row:{i}"),
            Cur::Btn(i) => self.buttons().get(i).map_or("ok", |b| b.id).to_string(),
        }
    }

    pub fn use_point(&mut self, id: &str) {
        self.free_view = false;
        if matches!(self.data, ScreenData::Table(_)) {
            return self.t_use(id);
        }
        if let ScreenData::Thumbnail(t) = &self.data {
            if id == THUMB {
                let (x, y) = t.centre();
                return self.thumb_point(x, y);
            }
        }
        if matches!(&self.data, ScreenData::Directives(d) if d.name == "pageform") && crate::proto::MSGBOX_KEYS.contains(&id) {
            if let Some(i) = self.buttons().iter().position(|b| b.id == id) {
                self.cur = Cur::Btn(i);
                self.events.push(json!({"kind": "button", "key": id}));
            }
            return;
        }
        if let Some(i) = id.strip_prefix("row:").and_then(|n| n.parse::<usize>().ok()) {
            if matches!(self.form.get(i), Some(Item::Row(r)) if matches!(r.kind, Kind::Text { .. }) && r.editable()) {
                self.cur = Cur::Row(i);
                self.row = i;
                self.text_toggle(i);
                return;
            }
            if let Some(Item::Row(_)) = self.form.get(i) {
                self.cur = Cur::Row(i);
                self.row = i;
                if let Some(Item::Row(r)) = self.form.get_mut(i) {
                    r.cycle();
                }
                self.form_event(i);
            }
            return;
        }
        if let Some(i) = id.strip_prefix("msg:").and_then(|n| n.parse::<usize>().ok()) {
            if i < self.count() {
                self.set_selected(i);
                self.body_scroll = 0.0;
                self.cur = Cur::Btn(0);
            }
            return;
        }
        let bs = self.buttons();
        if let Some((i, b)) = bs.iter().enumerate().find(|(_, b)| b.id == id) {
            self.cur = Cur::Btn(i);
            if tables::BUTTONS.contains(&id) {
                self.events.push(json!({"kind": "button", "key": id}));
                return;
            }
            self.outcome = Some(b.outcome.clone());
        }
    }

    fn next_row(&self, from: usize, dir: i32) -> Option<usize> {
        let editable = self.is_editable_form();
        let mut i = from as i64 + dir as i64;
        while i >= 0 && (i as usize) < self.form.len() {
            if matches!(&self.form[i as usize], Item::Row(r) if r.editable() || !editable) {
                return Some(i as usize);
            }
            i += dir as i64;
        }
        None
    }

    pub fn nav(&mut self, dir: &str) -> bool {
        self.free_view = false;
        if matches!(self.data, ScreenData::Table(_)) {
            return self.t_nav(dir);
        }
        if let ScreenData::Thumbnail(t) = &self.data {
            let (x, y) = t.centre();
            let (dx, dy) = ((t.w / 8).max(1), (t.h / 8).max(1));
            let (x, y) = match dir {
                "left" => (x - dx, y),
                "right" => (x + dx, y),
                "up" => (x, y - dy),
                "down" => (x, y + dy),
                _ => return false,
            };
            self.thumb_point(x, y);
            return true;
        }
        let n = self.count();
        let nb = self.buttons().len();
        match (self.cur.clone(), dir) {
            (Cur::Msg(i), "up") => {
                let i = i.saturating_sub(1);
                self.cur = Cur::Msg(i);
                self.set_selected(i);
                true
            }
            (Cur::Msg(i), "down") => {
                if i + 1 < n {
                    self.cur = Cur::Msg(i + 1);
                    self.set_selected(i + 1);
                } else {
                    self.cur = Cur::Btn(0);
                }
                true
            }
            (Cur::Msg(_), "left" | "right") if matches!(self.data, ScreenData::Briefing(_)) => {
                let n = self.slot_count();
                if n > 1 {
                    let d = if dir == "left" { n - 1 } else { 1 };
                    self.seat = (self.seat + d) % n;
                }
                true
            }
            (Cur::Msg(_), "left" | "right") => true,
            (Cur::Row(i), _) if self.edit_old.as_ref().is_some_and(|(r, _)| *r == i) => {
                self.text_nav(i, dir);
                true
            }
            (Cur::Row(i), "up") => {
                if let Some(j) = self.next_row(i, -1) {
                    self.cur = Cur::Row(j);
                    self.row = j;
                }
                true
            }
            (Cur::Row(i), "down") => {
                match self.next_row(i, 1) {
                    Some(j) => {
                        self.cur = Cur::Row(j);
                        self.row = j;
                    }
                    None => self.cur = Cur::Btn(0),
                }
                true
            }
            (Cur::Row(i), "left" | "right") => {
                let d = if dir == "left" { -1 } else { 1 };
                if let Some(Item::Row(r)) = self.form.get_mut(i) {
                    r.step(d);
                }
                self.form_event(i);
                true
            }
            (Cur::Btn(i), "left") => {
                self.cur = Cur::Btn(i.saturating_sub(1));
                true
            }
            (Cur::Btn(i), "right") => {
                self.cur = Cur::Btn((i + 1).min(nb - 1));
                true
            }
            (Cur::Btn(_), "up") if self.has_list() && n > 0 => {
                self.cur = Cur::Msg(self.selected);
                true
            }
            (Cur::Btn(_), "up") if self.has_form() && self.form_row(self.row).is_some() => {
                self.cur = Cur::Row(self.row);
                true
            }
            (Cur::Btn(_), "up" | "down") if self.scrolls() => {
                let max = n.saturating_sub(self.visible);
                self.first = if dir == "up" { self.first.saturating_sub(1) } else { (self.first + 1).min(max) };
                true
            }
            (Cur::Btn(_), "up" | "down") => true,
            _ => false,
        }
    }

    fn set_selected(&mut self, i: usize) {
        if i != self.selected {
            self.selected = i;
            self.body_scroll = 0.0;
            self.seat = self.seat.min(self.slot_count().saturating_sub(1));
        }
    }

    pub fn slot_count(&self) -> usize {
        match &self.data {
            ScreenData::Briefing(b) => b.units.get(self.selected).map_or(0, |u| u.slots.len()),
            _ => 0,
        }
    }

    pub fn back(&mut self) {
        self.free_view = false;
        match &self.data {
            ScreenData::Table(_) if self.confirm.is_some() => self.confirm = None,
            ScreenData::Table(_) if self.view.dossier => self.view.dossier = false,
            ScreenData::Table(_) | ScreenData::Thumbnail(_) => self.use_point("close"),
            ScreenData::Directives(_) if self.edit_old.is_some() => self.text_cancel(),
            ScreenData::Directives(d) if d.live => self.use_point("close"),
            ScreenData::Directives(d) if d.name == "msgbox" => self.outcome = Some(Outcome::Ok("esc")),
            _ => self.outcome = Some(Outcome::Cancel),
        }
    }

    fn form_event(&mut self, i: usize) {
        if !matches!(&self.data, ScreenData::Directives(d) if d.live) {
            return;
        }
        if let Some(Item::Row(r)) = self.form.get(i) {
            if let Some(v) = r.json() {
                self.events.push(json!({"kind": "set", "key": r.key, "value": v}));
            }
        }
    }

    pub fn update(&mut self, data: ScreenData) {
        match (&self.data, &data) {
            (ScreenData::Table(old), ScreenData::Table(new)) => {
                let old = old.clone();
                let mut data = data;
                if let ScreenData::Table(n) = &mut data {
                    if n.name == "seats" && old.tabs.len() == n.tabs.len() && old.tabs.iter().zip(&n.tabs).all(|(a, b)| a.name == b.name) {
                        n.tab = old.tab;
                    }
                }
                let ScreenData::Table(new) = &data else { unreachable!() };
                new.keep_view(&old, &mut self.view);
                if self.view.row.is_none() {
                    self.view.dossier = false;
                }
                self.data = data;
            }
            (ScreenData::Thumbnail(_), ScreenData::Thumbnail(_)) => self.data = data,
            (ScreenData::Directives(_), ScreenData::Directives(d)) => {
                let key = if let Cur::Row(i) = self.cur { self.form_row(i).map(|r| r.key.clone()) } else { None };
                let at_btn = matches!(self.cur, Cur::Btn(_));
                let _ = d;
                let typing = self.edit_old.as_ref().and_then(|(i, old)| self.form_row(*i).map(|r| (r.key.clone(), r.kind.clone(), old.clone())));
                self.form = form_of(&data);
                if let Some((k, kind, old)) = typing {
                    match self.form.iter().position(|it| matches!(it, Item::Row(r) if r.key == k)) {
                        Some(j) => {
                            if let Some(Item::Row(r)) = self.form.get_mut(j) {
                                r.kind = kind;
                            }
                            self.edit_old = Some((j, old));
                        }
                        None => self.edit_old = None,
                    }
                }
                self.data = data;
                let editable = self.is_editable_form();
                let pos = key.and_then(|k| self.form.iter().position(|i| matches!(i, Item::Row(r) if r.key == k)));
                self.row = pos.unwrap_or_else(|| self.form.iter().position(|i| matches!(i, Item::Row(r) if r.editable() || !editable)).unwrap_or(0));
                if !at_btn {
                    self.cur = Cur::Row(self.row);
                }
            }
            _ => {}
        }
    }

    pub fn letter(&mut self, c: char) -> bool {
        let c = c.to_ascii_uppercase().to_string();
        let id = self.buttons().iter().find(|b| b.mn.eq_ignore_ascii_case(&c)).map(|b| b.id);
        match id {
            Some(id) => {
                self.use_point(id);
                true
            }
            None => match self.tbl().and_then(|t| t.commands.iter().find(|k| k.mn.to_string() == c)).map(|k| k.key.clone()) {
                Some(key) if !self.view.dossier => {
                    self.confirm = None;
                    self.events.push(json!({"kind": "command", "key": key}));
                    true
                }
                _ => false,
            },
        }
    }

    pub fn scroll(&mut self, dir: i32, page: f32, max: f32) {
        self.body_scroll = (self.body_scroll + dir as f32 * page).clamp(0.0, max.max(0.0));
    }

    pub fn page(&mut self, dir: i32) {
        let (p, m) = (self.body_page, self.body_max);
        self.scroll(dir, p, m);
    }
}

fn action_btn(key: &str, side: &str) -> Option<Btn> {
    let b = |id: &'static str, pre: &'static str, mn: &'static str, post: &'static str| Btn { id, pre, mn, post, outcome: Outcome::Ok("close") };
    Some(match key {
        "authorize" if side == "raf" => b("authorize", "", "A", "uthorize"),
        "authorize" => b("authorize", "", "A", "uthorize a raid"),
        "respond" => b("respond", "", "A", "uthorize"),
        "frag" => b("frag", "", "F", "rag"),
        "intell" => b("intell", "", "I", "ntell"),
        "route" => b("route", "", "R", "oute"),
        "task" => b("task", "", "T", "ask"),
        "revector" => b("revector", "Re", "v", "ector"),
        "delete" => b("delete", "", "D", "elete"),
        "rtb" => b("rtb", "Return to ", "b", "ase"),
        "gruppe" => b("gruppe", "", "G", "ruppe"),
        "squadron" => b("squadron", "", "S", "quadron"),
        "patrol" => b("patrol", "Assign ", "p", "atrol"),
        "missionfolder" => b("missionfolder", "Mission ", "f", "older"),
        "load" => b("load", "", "L", "oad"),
        "save" => b("save", "", "S", "ave"),
        "overwrite" => b("overwrite", "Over", "w", "rite"),
        "tote" => b("tote", "", "T", "ote board"),
        "pick" => b("pick", "", "P", "ick"),
        "picktarget" => b("picktarget", "Choose the ", "t", "arget"),
        "afdossier" => b("afdossier", "", "G", "ame's airfield dossier"),
        "take" => b("take", "", "T", "ake this seat"),
        "leave" => b("leave", "", "L", "eave this seat"),
        "wpinsert" => b("wpinsert", "", "I", "nsert after"),
        "wpdelete" => b("wpdelete", "", "D", "elete"),
        "applyalt" => b("applyalt", "", "A", "pply this altitude to the whole route"),
        "newdogleg" => b("newdogleg", "", "N", "ew dog-leg"),
        "wpcentre" => b("wpcentre", "Centre on the ", "m", "ap"),
        _ => return None,
    })
}

const TEXT_CYCLE: &str = "ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789 ";

impl State {
    pub fn text_editing(&self) -> bool {
        self.edit_old.is_some()
    }

    fn text_row(&mut self, i: usize) -> Option<(&mut String, usize, &mut Option<usize>)> {
        match self.form.get_mut(i) {
            Some(Item::Row(FormRow { kind: Kind::Text { value, max, caret }, .. })) => Some((value, *max, caret)),
            _ => None,
        }
    }

    fn text_toggle(&mut self, i: usize) {
        if self.edit_old.as_ref().is_some_and(|(r, _)| *r == i) {
            if let Some((v, _, c)) = self.text_row(i) {
                *v = v.trim_end().to_string();
                *c = None;
            }
            self.edit_old = None;
            self.form_event(i);
            return;
        }
        if let Some((v, _, c)) = self.text_row(i) {
            let old = v.clone();
            *c = Some(old.chars().count());
            self.edit_old = Some((i, old));
        }
    }

    fn text_cancel(&mut self) {
        if let Some((i, old)) = self.edit_old.take() {
            if let Some((v, _, c)) = self.text_row(i) {
                *v = old;
                *c = None;
            }
        }
    }

    fn text_nav(&mut self, i: usize, dir: &str) {
        let Some((v, max, c)) = self.text_row(i) else { return };
        let mut ch: Vec<char> = v.chars().collect();
        let mut k = c.unwrap_or(ch.len()).min(ch.len());
        let cyc: Vec<char> = TEXT_CYCLE.chars().collect();
        match dir {
            "left" => k = k.saturating_sub(1),
            "right" if k < ch.len() => k += 1,
            "right" if ch.len() < max => {
                ch.push(' ');
                k = ch.len();
            }
            "up" | "down" => {
                if k == 0 {
                    if ch.len() >= max {
                        return;
                    }
                    ch.insert(0, ' ');
                    k = 1;
                }
                let at = cyc.iter().position(|x| *x == ch[k - 1]).unwrap_or(cyc.len() - 1);
                let n = cyc.len();
                ch[k - 1] = cyc[if dir == "up" { (at + 1) % n } else { (at + n - 1) % n }];
            }
            _ => {}
        }
        *v = ch.into_iter().collect();
        *c = Some(k);
    }

    pub fn text_key(&mut self, text: &str) -> bool {
        let Some(i) = self.edit_old.as_ref().map(|(r, _)| *r) else { return false };
        let Some((v, max, c)) = self.text_row(i) else { return false };
        let mut ch: Vec<char> = v.chars().collect();
        let mut k = c.unwrap_or(ch.len()).min(ch.len());
        let mut it = text.chars();
        let (Some(x), None) = (it.next(), it.next()) else { return false };
        match x {
            '\u{8}' if k > 0 => {
                ch.remove(k - 1);
                k -= 1;
            }
            '\u{7f}' if k < ch.len() => {
                ch.remove(k);
            }
            '\u{8}' | '\u{7f}' => {}
            x if !x.is_control() && !('\u{e000}'..='\u{f8ff}').contains(&x) => {
                if ch.len() >= max {
                    return true;
                }
                ch.insert(k, x);
                k += 1;
            }
            _ => return false,
        }
        *v = ch.into_iter().collect();
        *c = Some(k);
        true
    }
}

fn intern(s: &str) -> &'static str {
    use std::collections::HashSet;
    use std::sync::{Mutex, OnceLock};
    static SET: OnceLock<Mutex<HashSet<&'static str>>> = OnceLock::new();
    let mut set = SET.get_or_init(|| Mutex::new(HashSet::new())).lock().unwrap_or_else(|e| e.into_inner());
    if let Some(x) = set.get(s) {
        return x;
    }
    let x: &'static str = Box::leak(s.to_string().into_boxed_str());
    set.insert(x);
    x
}

fn msgbox_buttons(labels: &[(String, String)], taken: &[char]) -> Vec<Btn> {
    let mut taken = taken.to_vec();
    labels.iter().map(|(k, l)| {
        let id: &'static str = crate::proto::MSGBOX_KEYS.iter().copied().find(|x| *x == k.as_str()).unwrap_or("b0");
        let at = l.char_indices().find(|(_, c)| c.is_ascii_alphanumeric() && !taken.contains(&c.to_ascii_uppercase()));
        let (pre, mn, post) = match at {
            Some((i, c)) => {
                taken.push(c.to_ascii_uppercase());
                (&l[..i], &l[i..i + c.len_utf8()], &l[i + c.len_utf8()..])
            }
            None => (l.as_str(), "", ""),
        };
        Btn { id, pre: intern(pre), mn: intern(mn), post: intern(post), outcome: Outcome::Ok(id) }
    }).collect()
}

fn screen_btn(key: &str) -> Option<Btn> {
    let b = |id: &'static str, pre: &'static str, mn: &'static str, post: &'static str| Btn { id, pre, mn, post, outcome: Outcome::Ok("close") };
    Some(match key {
        "pause" => b("pause", "", "P", "ause"),
        "play" => b("play", "P", "l", "ay"),
        "fastforward" => b("fastforward", "", "F", "ast forward"),
        "timecontrol" => b("timecontrol", "", "T", "ime controls"),
        "sqdiary" => b("sqdiary", "", "S", "quadron diary"),
        "airfield" => b("airfield", "", "A", "irfield"),
        "gamewin" => b("gamewin", "Show the ", "g", "ame's window"),
        "centre" => b("centre", "Ce", "n", "tre"),
        "zoom" => b("zoom", "", "Z", "oom"),
        "photo" => b("photo", "", "P", "hoto"),
        "reconn" => b("reconn", "", "R", "econnaissance"),
        "fighters" => b("fighters", "", "F", "ighters"),
        "raid" => b("raid", "", "A", "uthorize a raid"),
        "patrolhere" => b("patrolhere", "Pa", "t", "rol"),
        "bombers" => b("bombers", "", "B", "ombers"),
        "flyit" => b("flyit", "", "F", "ly"),
        "favourite" => b("favourite", "Favourite ", "u", "nit"),
        "details" => b("details", "", "D", "etails"),
        "units" => b("units", "", "U", "nits"),
        "rename" => b("rename", "", "R", "ename the pilot"),
        "savename" => b("savename", "Save under a ", "n", "ame"),
        "flyflight" => b("flyflight", "", "F", "ly in this flight"),
        "msnfolder" => b("msnfolder", "", "M", "ission Folder"),
        "hostlist" => b("hostlist", "", "H", "ostiles List"),
        "flynow" => b("flynow", "", "F", "ly"),
        "chat" => b("chat", "", "C", "hat"),
        "mine" => b("mine", "", "R", "eturn to player"),
        "unassign" => b("unassign", "", "U", "nassign me"),
        "leavegame" => b("leavegame", "Leave the ", "g", "ame"),
        "prev" => b("prev", "", "P", "revious waypoint"),
        "next" => b("next", "", "N", "ext waypoint"),
        "insert" => b("insert", "", "I", "nsert a waypoint after this one"),
        "delete" => b("delete", "", "D", "elete this waypoint"),
        "route" => b("route", "", "R", "oute"),
        _ => return None,
    })
}

fn screen_btn_on(name: &str, key: &str) -> Option<Btn> {
    if name == "waypoint" && key == "centre" {
        return Some(Btn { id: "centre", pre: "Centre the ", mn: "m", post: "ap on it", outcome: Outcome::Ok("close") });
    }
    screen_btn(key)
}

pub const THUMB: &str = "thumb";

impl State {
    pub fn thumb_point(&mut self, x: i64, y: i64) {
        let ScreenData::Thumbnail(t) = &mut self.data else { return };
        let (x, y) = t.clamp(x, y);
        if let Some(v) = t.view.as_mut() {
            v[0] = x - v[2] / 2;
            v[1] = y - v[3] / 2;
        }
        self.events.push(json!({"kind": "point", "x": x, "y": y}));
    }
}

impl State {
    fn tbl(&self) -> Option<&tables::Table> {
        if let ScreenData::Table(t) = &self.data { Some(t) } else { None }
    }

    pub fn t_zones(&self) -> Vec<Zone> {
        let Some(t) = self.tbl() else { return vec![] };
        let mut z = vec![];
        if t.tabs.len() > 1 {
            z.push(Zone::Tabs);
        }
        if !t.filters.is_empty() {
            z.push(Zone::Filters);
        }
        z.push(Zone::Header);
        if !t.cur_tab().rows.is_empty() {
            z.push(Zone::Rows);
        }
        z.push(Zone::Btn);
        z
    }

    pub fn t_row_index(&self) -> usize {
        let Some(t) = self.tbl() else { return 0 };
        let rows = t.ordered(&self.view);
        self.view.row.and_then(|id| rows.iter().position(|r| r.id == id)).unwrap_or(0)
    }

    fn t_info(&self, t: &tables::Table) -> String {
        if let Some(q) = self.confirm.as_ref().and_then(|(k, id)| t.confirm_text(k, *id)) {
            return format!("{q}   Esc or another key cancels.");
        }
        if !self.note.is_empty() {
            return self.note.clone();
        }
        let n = t.cur_tab().rows.len();
        let sorted = match self.view.sort {
            Some((c, d)) if c < t.cur_tab().columns.len() => format!("   Sorted by {} ({})", t.cur_tab().columns[c].label, if d { "largest first" } else { "smallest first" }),
            _ => String::new(),
        };
        match self.view.zone {
            Zone::Rows if self.view.dossier => "Esc or B goes back to the list.".into(),
            _ if n == 0 && t.filters.is_empty() => if t.intro.is_empty() { "Nothing to show yet.".into() } else { format!("Nothing to show yet.   {}", t.intro) },
            _ if n == 0 => "Nothing matches. Change a filter above.".into(),
            Zone::Rows => format!("Row {} of {}{}{}", self.t_row_index() + 1, n, sorted, if t.intro.is_empty() { String::new() } else { format!("   {}", t.intro) }),
            _ if !t.intro.is_empty() => format!("{}{}", t.intro, sorted),
            _ => sorted.trim().to_string(),
        }
    }

    fn t_body(&self, t: &tables::Table) -> Option<(String, String)> {
        if !self.view.dossier {
            return None;
        }
        let rows = t.ordered(&self.view);
        let r = rows.get(self.t_row_index())?;
        let tab = t.cur_tab();
        let mut text = String::new();
        if r.detail.is_empty() {
            for (c, cell) in tab.columns.iter().zip(&r.cells) {
                text += &format!("{}: {}\n", c.label, cell);
            }
            return Some((r.cells.first().cloned().unwrap_or_default(), text));
        }
        Some((r.detail[0].clone(), r.detail[1..].join("\n")))
    }

    fn t_buttons(&self, t: &tables::Table) -> Vec<Btn> {
        let close = if matches!(t.name.as_str(), "unitpick" | "targetpick") { Btn { id: "close", pre: "", mn: "C", post: "ancel", outcome: Outcome::Ok("close") } } else { Btn { id: "close", pre: "", mn: "C", post: "lose", outcome: Outcome::Ok("close") } };
        let mut v = vec![];
        if self.view.dossier {
            v.push(Btn { id: "back", pre: "", mn: "B", post: "ack to the list", outcome: Outcome::Ok("close") });
        } else if t.open && !t.cur_tab().rows.is_empty() {
            v.push(match t.name.as_str() {
                "logbook" => Btn { id: "open", pre: "", mn: "O", post: "pen the combat report", outcome: Outcome::Ok("close") },
                "targetlist" => Btn { id: "open", pre: "", mn: "D", post: "etails", outcome: Outcome::Ok("close") },
                "missionfolder" | "hostiles" => Btn { id: "open", pre: "Show on ", mn: "m", post: "ap", outcome: Outcome::Ok("close") },
                "strip" => Btn { id: "open", pre: "", mn: "O", post: "pen", outcome: Outcome::Ok("close") },
                "route" => Btn { id: "open", pre: "", mn: "O", post: "pen the waypoint", outcome: Outcome::Ok("close") },
                "unitpick" => Btn { id: "open", pre: "Choose this ", mn: "u", post: "nit", outcome: Outcome::Ok("close") },
                "targetpick" if t.tab == 1 => Btn { id: "open", pre: "Choose this ", mn: "p", post: "art", outcome: Outcome::Ok("close") },
                "targetpick" => Btn { id: "open", pre: "Choose this ", mn: "t", post: "arget", outcome: Outcome::Ok("close") },
                _ => Btn { id: "open", pre: "", mn: "O", post: "pen the squadron", outcome: Outcome::Ok("close") },
            });
            for k in self.view.row.map_or(vec![], |id| t.row_actions(id)) {
                if let Some(b) = action_btn(k, &t.side) {
                    v.push(b);
                }
            }
        } else if !t.open {
            if t.cur_tab().rows.iter().any(|r| !r.detail.is_empty()) {
                v.push(Btn { id: "dossier", pre: "", mn: "D", post: "ossier", outcome: Outcome::Ok("close") });
            }
            for k in self.view.row.map_or(vec![], |id| t.row_actions(id)) {
                if let Some(b) = action_btn(k, &t.side) {
                    v.push(b);
                }
            }
        }
        if !self.view.dossier {
            let own_row = v.iter().any(|b| b.id == "leave");
            v.extend(t.buttons.iter().filter(|k| !(own_row && k.as_str() == "unassign")).filter_map(|k| screen_btn(k)));
        }
        if !(t.name == "seats" && t.buttons.iter().any(|b| b == "leavegame")) {
            v.push(close);
        }
        v
    }

    fn t_point(&self) -> String {
        match self.view.zone {
            Zone::Tabs => format!("tabsel:{}", t_tab(self)),
            Zone::Filters => format!("filt:{}", self.view.filter),
            Zone::Header => format!("col:{}", self.view.col),
            Zone::Rows => format!("trow:{}", self.view.row.unwrap_or(-1)),
            Zone::Btn => match self.cur {
                Cur::Btn(i) => self.buttons().get(i).map_or("close", |b| b.id).to_string(),
                _ => "close".to_string(),
            },
        }
    }

    fn t_fit(&mut self) {
        let n = self.count();
        let i = self.t_row_index();
        if i < self.first {
            self.first = i;
        } else if i >= self.first + self.visible {
            self.first = i + 1 - self.visible;
        }
        self.first = self.first.min(n.saturating_sub(self.visible));
    }

    fn t_filter_step(&mut self, i: usize, d: i64) {
        let ScreenData::Table(t) = &mut self.data else { return };
        if let Some(f) = t.filters.get_mut(i) {
            f.value = (f.value as i64 + d).rem_euclid(f.options.len() as i64) as usize;
            self.events.push(json!({"kind": "filter", "key": f.key, "value": f.value}));
        }
    }

    fn t_set_tab(&mut self, i: usize) {
        let ScreenData::Table(t) = &mut self.data else { return };
        let i = i.min(t.tabs.len() - 1);
        if i != t.tab {
            t.tab = i;
            self.events.push(json!({"kind": "tab", "index": i}));
            let t2 = t.clone();
            t2.keep_view(&t2, &mut self.view);
            self.view.row = t2.ordered(&self.view).first().map(|r| r.id);
            self.view.dossier = false;
            self.first = 0;
        }
    }

    fn t_sort(&mut self, c: usize) {
        self.view.sort = match self.view.sort {
            Some((x, false)) if x == c => Some((c, true)),
            Some((x, true)) if x == c => None,
            _ => Some((c, false)),
        };
        self.first = 0;
    }

    fn t_open_row(&mut self) {
        let Some(t) = self.tbl() else { return };
        let Some(id) = self.view.row.filter(|id| t.cur_tab().rows.iter().any(|r| r.id == *id)) else { return };
        if let Some(c) = t.commands.iter().find(|c| c.row == id) {
            self.events.push(json!({"kind": "command", "key": c.key}));
        } else if t.open {
            self.events.push(json!({"kind": "open", "id": id}));
        } else if t.cur_tab().rows.iter().any(|r| r.id == id && !r.detail.is_empty()) {
            self.view.dossier = true;
            self.body_scroll = 0.0;
        }
    }

    fn t_action(&mut self, key: &str) {
        let Some(t) = self.tbl() else { return };
        let Some(id) = self.view.row.filter(|id| t.cur_tab().rows.iter().any(|r| r.id == *id)) else { return };
        if !t.row_actions(id).contains(&key) {
            return;
        }
        if t.confirm_text(key, id).is_some() && self.confirm != Some((key.to_string(), id)) {
            self.confirm = Some((key.to_string(), id));
            return;
        }
        self.confirm = None;
        self.events.push(json!({"kind": "action", "key": key, "id": id}));
    }

    fn t_cursor_to_mine(&mut self) {
        let ScreenData::Table(t) = &mut self.data else { return };
        let Some(r) = t.tabs.first().and_then(|tab| tab.rows.iter().find(|r| r.cells.last().is_some_and(|c| c.starts_with("You (")))).map(|r| r.id) else { return };
        t.tab = 0;
        self.view.row = Some(r);
        self.view.zone = Zone::Rows;
        self.view.dossier = false;
    }

    fn t_use(&mut self, id: &str) {
        if self.confirm.as_ref().is_some_and(|(k, _)| k != id) {
            self.confirm = None;
        }
        let Some(t) = self.tbl() else { return };
        if tables::BUTTONS.contains(&id) && (t.buttons.iter().any(|b| b == id) || !tables::ACTIONS.contains(&id)) {
            if t.buttons.iter().any(|b| b == id) {
                self.view.zone = Zone::Btn;
                if let Some(i) = self.buttons().iter().position(|b| b.id == id) {
                    self.cur = Cur::Btn(i);
                }
                self.events.push(json!({"kind": "button", "key": id}));
                if id == "mine" {
                    self.t_cursor_to_mine();
                }
            }
            return;
        }
        let (nrows, nfilt, ntabs) = (t.cur_tab().rows.len(), t.filters.len(), t.tabs.len());
        if let Some(i) = id.strip_prefix("filt:").and_then(|n| n.parse::<usize>().ok()).filter(|i| *i < nfilt) {
            self.view.zone = Zone::Filters;
            self.view.filter = i;
            return self.t_filter_step(i, 1);
        }
        if let Some(i) = id.strip_prefix("tabsel:").and_then(|n| n.parse::<usize>().ok()).filter(|i| *i < ntabs) {
            self.view.zone = Zone::Tabs;
            return self.t_set_tab(i);
        }
        if let Some(c) = id.strip_prefix("col:").and_then(|n| n.parse::<usize>().ok()) {
            self.view.zone = Zone::Header;
            self.view.col = c;
            return self.t_sort(c);
        }
        if let Some(r) = id.strip_prefix("trow:").and_then(|n| n.parse::<i64>().ok()) {
            if nrows > 0 {
                self.view.zone = Zone::Rows;
                self.view.row = Some(r);
                self.t_open_row();
            }
            return;
        }
        match id {
            "tab" | "filt" => {}
            "open" => self.t_open_row(),
            a if tables::ACTIONS.contains(&a) => self.t_action(a),
            "dossier" => {
                self.view.zone = Zone::Rows;
                self.t_open_row()
            }
            "back" => self.view.dossier = false,
            _ => {
                let bs = self.buttons();
                if let Some((i, b)) = bs.iter().enumerate().find(|(_, b)| b.id == id) {
                    self.cur = Cur::Btn(i);
                    self.outcome = Some(b.outcome.clone());
                }
            }
        }
    }

    fn t_nav(&mut self, dir: &str) -> bool {
        self.confirm = None;
        let Some(t) = self.tbl() else { return false };
        let (nrows, nfilt, ntabs, ncols) = (t.cur_tab().rows.len(), t.filters.len(), t.tabs.len(), t.cur_tab().columns.len());
        let order: Vec<i64> = t.ordered(&self.view).iter().map(|r| r.id).collect();
        let zones = self.t_zones();
        let at = zones.iter().position(|z| *z == self.view.zone).unwrap_or(0);
        let nb = self.buttons().len();
        if self.view.dossier {
            match dir {
                "up" => self.page(-1),
                "down" => self.page(1),
                _ => {}
            }
            return true;
        }
        let up = |s: &mut State| {
            if at > 0 {
                s.view.zone = zones[at - 1];
            }
        };
        match (self.view.zone, dir) {
            (Zone::Tabs, "left") => self.t_set_tab(t_tab(self).saturating_sub(1)),
            (Zone::Tabs, "right") => self.t_set_tab((t_tab(self) + 1).min(ntabs - 1)),
            (Zone::Filters, "left") => self.view.filter = self.view.filter.saturating_sub(1),
            (Zone::Filters, "right") => self.view.filter = (self.view.filter + 1).min(nfilt.saturating_sub(1)),
            (Zone::Header, "left") => self.view.col = self.view.col.saturating_sub(1),
            (Zone::Header, "right") => self.view.col = (self.view.col + 1).min(ncols - 1),
            (Zone::Rows, "up") => {
                let i = order.iter().position(|id| Some(*id) == self.view.row).unwrap_or(0);
                if i == 0 {
                    up(self);
                } else {
                    self.view.row = Some(order[i - 1]);
                }
            }
            (Zone::Rows, "down") => {
                let i = order.iter().position(|id| Some(*id) == self.view.row).unwrap_or(0);
                if i + 1 < nrows {
                    self.view.row = Some(order[i + 1]);
                } else {
                    self.view.zone = Zone::Btn;
                    self.cur = Cur::Btn(0);
                }
            }
            (Zone::Rows, "left" | "right") => {}
            (Zone::Btn, "left") => self.cur = Cur::Btn(match self.cur { Cur::Btn(i) => i.saturating_sub(1), _ => 0 }),
            (Zone::Btn, "right") => self.cur = Cur::Btn(match self.cur { Cur::Btn(i) => (i + 1).min(nb - 1), _ => 0 }),
            (_, "up") => up(self),
            (_, "down") => {
                if at + 1 < zones.len() {
                    self.view.zone = zones[at + 1];
                    if self.view.zone == Zone::Btn {
                        self.cur = Cur::Btn(0);
                    }
                }
            }
            (Zone::Btn, _) => {}
            _ => return false,
        }
        true
    }

    pub fn t_shoulder(&mut self, d: i64) -> bool {
        if matches!(self.data, ScreenData::Table(_)) && self.view.zone == Zone::Filters && !self.view.dossier {
            let i = self.view.filter;
            self.t_filter_step(i, d);
            return true;
        }
        false
    }
}

fn t_tab(s: &State) -> usize {
    match &s.data {
        ScreenData::Table(t) => t.tab,
        _ => 0,
    }
}

fn form_of(data: &ScreenData) -> Vec<Item> {
    match data {
        ScreenData::Directives(d) => d
            .sections
            .iter()
            .flat_map(|s| {
                let ro = !d.commander;
                std::iter::once(Item::Title(s.title.clone())).chain(s.rows.iter().cloned().map(move |mut r| {
                    r.readonly |= ro;
                    Item::Row(r)
                }))
            })
            .collect(),
        ScreenData::Intercept(i) => {
            let _ = i;
            let mut v = vec![];
            v.push(Item::Row(FormRow { key: "left".into(), label: "Time left".into(), kind: Kind::Info { text: String::new() }, readonly: false, note: "BoB's own countdown: the offer is accepted when it reaches 0.".into() }));
            v.push(Item::Row(FormRow { key: "dontshow".into(), label: "Do not ask me again (scramble automatically)".into(), kind: Kind::Bool { value: i.dontshow }, readonly: false, note: "On: later offers are accepted without asking.".into() }));
            v
        }
        _ => vec![],
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::proto::sample;

    fn st(n: &str) -> State {
        State::new(ScreenData::parse(n, &sample(n).unwrap()).unwrap())
    }

    #[test]
    fn the_cursor_starts_on_ok_and_ok_sends_the_screens_action() {
        for (n, want) in [("enddayreview", "continue"), ("orders", "continue"), ("debrief", "ok")] {
            let mut s = st(n);
            assert_eq!(s.cur, Cur::Btn(0));
            s.use_point("ok");
            assert_eq!(s.outcome, Some(Outcome::Ok(want)), "{n}");
        }
    }

    #[test]
    fn up_from_ok_reaches_the_messages_and_the_cursor_changes_the_message() {
        let mut s = st("enddayreview");
        assert_eq!(s.selected, 0);
        assert!(s.nav("up"));
        assert_eq!(s.cur, Cur::Msg(0));
        s.nav("down");
        assert_eq!((s.cur.clone(), s.selected), (Cur::Msg(1), 1));
        assert_eq!(s.body().unwrap().1, "Two squadrons of 11 Group were withdrawn to quieter airfields. Replacement pilots have arrived at Hornchurch and Northolt.");
        s.nav("down");
        s.nav("down");
        assert_eq!(s.cur, Cur::Btn(0), "down past the last message lands on OK");
        s.nav("right");
        assert_eq!(s.cur, Cur::Btn(0), "OK is the only button (CAMPWIN-4: no game's own screen)");
    }

    #[test]
    fn a_on_a_message_goes_to_ok_and_b_style_cancel_is_the_own_button() {
        let mut s = st("enddayreview");
        s.nav("up");
        s.nav("down");
        s.use_point(&s.point_id());
        assert_eq!(s.cur, Cur::Btn(0));
        assert!(s.outcome.is_none());
        s.back();
        assert_eq!(s.outcome, Some(Outcome::Cancel));
    }

    #[test]
    fn orders_and_debrief_have_no_list_cursor() {
        let mut s = st("orders");
        assert!(!s.has_list());
        assert!(s.nav("up"), "a direction is used (nothing to move to), the layer does not search for points");
        assert_eq!(s.cur, Cur::Btn(0));
        assert_eq!(s.data_rows().len(), 3);
        assert_eq!(s.header().unwrap()[2], "Target");
        let d = st("debrief");
        assert_eq!(d.data_rows()[0].cols[0], "Squadron");
        assert_eq!(d.data_rows()[0].cols[1], "56 Squadron");
        assert_eq!(d.data_rows().len(), 9);
    }

    #[test]
    fn the_quick_debrief_offers_the_pages_replay_view_and_save() {
        let s = st("debrief");
        let ids: Vec<&str> = s.buttons().iter().map(|b| b.id).collect();
        assert_eq!(ids, ["ok", "savereplay"], "View is held back until BoB says view");
        let mut w = st("debrief");
        assert!(w.letter('s'));
        assert_eq!(w.outcome, Some(Outcome::Ok("savereplay")));
        let mut j = sample("debrief").unwrap();
        j["view"] = serde_json::json!(true);
        let mut v = State::new(ScreenData::parse("debrief", &j).unwrap());
        assert_eq!(v.buttons().iter().map(|b| b.id).collect::<Vec<_>>(), ["ok", "viewreplay", "savereplay"]);
        assert!(v.letter('v'));
        assert_eq!(v.outcome, Some(Outcome::Ok("viewreplay")));
        let mut j = sample("debrief").unwrap();
        j["replay"] = serde_json::json!(false);
        assert_eq!(State::new(ScreenData::parse("debrief", &j).unwrap()).buttons().len(), 1);
        assert_eq!(st("campdebrief").buttons().iter().map(|b| b.id).collect::<Vec<_>>(), ["ok"]);
        j["replay"] = serde_json::json!(true);
        j["note"] = serde_json::json!("Replay saved as \"Quick mission 2026-12-07 10-00-00\".");
        assert!(State::new(ScreenData::parse("debrief", &j).unwrap()).info().starts_with("Replay saved as"));
    }

    #[test]
    fn analyse_this_fight_is_offered_only_when_bob_says_so() {
        assert!(!st("debrief").buttons().iter().any(|b| b.id == "analyse"), "default: not offered");
        assert!(!st("campdebrief").buttons().iter().any(|b| b.id == "analyse"));
        let with = |n: &str, f: &dyn Fn(&mut serde_json::Value)| {
            let mut j = sample(n).unwrap();
            j["analyse"] = serde_json::json!(true);
            f(&mut j);
            State::new(ScreenData::parse(n, &j).unwrap())
        };
        let q = with("debrief", &|_| {});
        assert_eq!(q.buttons().iter().map(|b| b.id).collect::<Vec<_>>(), ["ok", "savereplay", "analyse"]);
        assert!(q.info().contains("Analyse this fight"), "{}", q.info());
        let a = q.buttons().into_iter().find(|b| b.id == "analyse").unwrap();
        assert_eq!(a.label(), "Analyse this fight");
        let mut k = with("debrief", &|_| {});
        assert!(k.letter('a'));
        assert_eq!(k.outcome, Some(Outcome::Ok("analyse")));
        let n = with("debrief", &|j| j["replay"] = serde_json::json!(false));
        assert_eq!(n.buttons().iter().map(|b| b.id).collect::<Vec<_>>(), ["ok", "analyse"]);
        let mut c = with("campdebrief", &|_| {});
        assert_eq!(c.buttons().iter().map(|b| b.id).collect::<Vec<_>>(), ["ok", "analyse"]);
        assert!(c.info().contains("Analyse this fight"), "{}", c.info());
        assert!(c.letter('a'));
        assert_eq!(c.outcome, Some(Outcome::Ok("analyse")));
        let noted = with("campdebrief", &|j| j["note"] = serde_json::json!("The Replay Lab window shows this fight with its analysis."));
        assert!(noted.info().starts_with("The Replay Lab window shows"), "{}", noted.info());
        assert!(noted.info().ends_with("OK goes back to the map."), "{}", noted.info());
    }

    #[test]
    fn the_campaign_debrief_has_the_combat_report_and_the_log_book() {
        let s = st("campdebrief");
        let rows: Vec<(String, String)> = s.data_rows().iter().map(|r| (r.cols[0].clone(), r.cols[1].clone())).collect();
        let want = [("Squadron", "56 Squadron"), ("Aircraft", "Defiant"), ("Duty", "Intercept"), ("Enemy aircraft seen", "24"), ("Enemy types", "16 Ju 88 and 8 Bf 110"),
            ("Enemy casualties (yours/all)", "1/2 Ju 88"), ("Time of attack", "15:20"), ("Place of attack", "Over Dover"), ("Height of enemy", "12000 ft"), ("Claims", "1"),
            ("Our aircraft lost", "None"), ("Our pilots lost", "None"), ("Remarks", "Canopy disintegrated.")];
        assert_eq!(rows, want.iter().map(|(a, b)| (a.to_string(), b.to_string())).collect::<Vec<_>>());
        assert!(s.info().starts_with("OK goes back to the map"), "never \"to the launcher\": {}", s.info());
        assert!(s.scrolls(), "a long debrief scrolls");
        let mut j = sample("campdebrief").unwrap();
        j["side"] = serde_json::json!("lw");
        j["logbook"]["hour"] = serde_json::json!("");
        j["attack"]["time"] = serde_json::json!("");
        j["logbook"]["hour"] = serde_json::json!("08:07");
        j["diary"] = serde_json::json!("A good day.");
        let l = State::new(ScreenData::parse("campdebrief", &j).unwrap());
        let rows: Vec<(String, String)> = l.data_rows().iter().map(|r| (r.cols[0].clone(), r.cols[1].clone())).collect();
        assert_eq!(rows[0].0, "Gruppe");
        assert!(rows.contains(&("Take-off time".into(), "08:07".into())), "{rows:?}");
        assert_eq!(rows.last().unwrap(), &("General report".to_string(), "A good day.".to_string()));
        assert_eq!(st("debrief").data_rows().len(), 9);
    }

    #[test]
    fn an_empty_debrief_says_so() {
        let d = ScreenData::parse("debrief", &serde_json::json!({"side": "raf", "unit": "", "enemy": {"count": "", "type": ""}, "attack": {}, "lost": {"aircraft": "", "pilots": ""}})).unwrap();
        assert!(State::new(d).info().starts_with("No combat report"));
        assert!(st("debrief").info().starts_with("OK goes back"));
    }

    #[test]
    fn letters_and_scrolling() {
        let mut s = st("orders");
        assert!(!s.letter('x'));
        assert!(s.letter('O'));
        assert_eq!(s.outcome, Some(Outcome::Ok("continue")));
        let mut s = st("debrief");
        assert!(!s.letter('g'), "CAMPWIN-4: no game's own screen");
        s.back();
        assert_eq!(s.outcome, Some(Outcome::Cancel), "B still asks BoB, which asks again");
        s.scroll(1, 100.0, 150.0);
        s.scroll(1, 100.0, 150.0);
        assert_eq!(s.body_scroll, 150.0);
        s.scroll(-1, 400.0, 150.0);
        assert_eq!(s.body_scroll, 0.0);
    }

    #[test]
    fn fit_keeps_the_selected_message_visible() {
        let mut s = st("enddayreview");
        s.fit(2);
        s.nav("up");
        s.nav("down");
        s.fit(2);
        assert_eq!(s.first, 0);
        s.nav("down");
        s.fit(2);
        assert_eq!(s.first, 1, "the list scrolled so message 2 shows");
    }

    #[test]
    fn a_text_row_is_typed_with_the_keys_and_the_pad_and_sends_its_value() {
        let mut s = State::new(ScreenData::parse("textentry", &sample("textentry").unwrap()).unwrap());
        let i = s.form.iter().position(|it| matches!(it, Item::Row(r) if r.key == "name")).unwrap();
        s.use_point(&format!("row:{i}"));
        assert!(s.text_editing());
        assert!(s.text_key("\u{8}") && s.text_key("y") && s.text_key(" "));
        s.cur = Cur::Row(i);
        assert!(s.nav("up"), "up changes the letter before the caret (a space becomes A)");
        assert!(s.nav("right"), "right at the end makes room for one more");
        assert!(s.nav("down"), "down from a space wraps to 9");
        assert_eq!(s.form_row(i).unwrap().text(), "AnyA9|");
        s.use_point(&format!("row:{i}"));
        assert!(!s.text_editing());
        assert_eq!(s.events.last().unwrap(), &json!({"kind": "set", "key": "name", "value": "AnyA9"}));
        s.use_point(&format!("row:{i}"));
        assert!(s.text_key("Z"));
        s.back();
        assert!(!s.text_editing());
        assert_eq!(s.form_row(i).unwrap().text(), "AnyA9");
    }

    fn form(n: &str, key: &str) -> State {
        State::new(ScreenData::parse(n, &sample(key).unwrap()).unwrap())
    }

    #[test]
    fn commander_directives_start_on_the_first_row_and_skip_the_titles() {
        let mut s = form("rafdirectives", "rafdirectives");
        assert_eq!(s.cur, Cur::Row(1), "index 0 is the first section's title");
        s.nav("down");
        assert_eq!(s.cur, Cur::Row(2));
        s.nav("down");
        assert_eq!(s.cur, Cur::Row(5), "the title at 3 and the info row at 4 are skipped: the cursor stops on what can change");
        s.nav("up");
        s.nav("up");
        s.nav("up");
        assert_eq!(s.cur, Cur::Row(1), "up stops at the first row");
        assert_eq!(s.buttons().len(), 2);
        assert_eq!(s.buttons().iter().map(|b| b.mn).collect::<Vec<_>>(), ["I", "B"]);
    }

    #[test]
    fn numbers_stop_at_their_limits_bools_flip_and_a_cycles() {
        let mut s = form("rafdirectives", "rafdirectives");
        s.nav("down");
        for _ in 0..30 {
            s.nav("right");
        }
        assert_eq!(s.form_row(2).unwrap().text(), "19 aircraft");
        s.use_point("row:2");
        assert_eq!(s.form_row(2).unwrap().text(), "0 aircraft", "A on the highest number goes back to the lowest");
        for _ in 0..3 {
            s.nav("left");
        }
        assert_eq!(s.form_row(2).unwrap().text(), "0 aircraft");
        let i = s.form.iter().position(|x| matches!(x, Item::Row(r) if r.key == "sr_sweep")).unwrap();
        assert_eq!(s.form_row(i).unwrap().text(), "Yes");
        s.use_point(&format!("row:{i}"));
        assert_eq!(s.form_row(i).unwrap().text(), "No");
        s.nav("left");
        assert_eq!(s.form_row(i).unwrap().text(), "Yes", "left flips a bool too");
        let c = s.form.iter().position(|x| matches!(x, Item::Row(r) if r.key == "unit_size")).unwrap();
        s.use_point(&format!("row:{c}"));
        assert_eq!(s.form_row(c).unwrap().text(), "Paired squadrons");
        s.nav("left");
        s.nav("left");
        assert_eq!(s.form_row(c).unwrap().text(), "Big wing");
    }

    #[test]
    fn issue_sends_every_changeable_row_with_the_new_values() {
        let mut s = form("rafdirectives", "rafdirectives");
        s.nav("down");
        s.nav("left");
        s.letter('i');
        assert_eq!(s.outcome, Some(Outcome::Ok("accept")));
        let m = s.reply_extra();
        let set = m["settings"].as_object().unwrap();
        assert_eq!(set["rest_avail"], json!(5));
        assert_eq!(set["rest_cat"], json!(1));
        assert_eq!(set["auto_scramble"], json!(false));
        assert!(!set.contains_key("gr11_free") && set.len() == 18);
    }

    #[test]
    fn back_is_an_action_without_settings_and_g_is_the_own_screen() {
        let mut s = form("lwdirectives", "lwdirectives");
        assert!(s.letter('b'));
        assert_eq!(s.outcome, Some(Outcome::Ok("back")));
        assert!(s.reply_extra().is_empty());
        let mut s = form("lwdirectives", "lwdirectives");
        assert!(!s.letter('G'), "CAMPWIN-4: no game's own screen");
        s.back();
        assert_eq!(s.outcome, Some(Outcome::Cancel));
        assert!(!s.letter('z'));
    }

    #[test]
    fn a_page_question_has_up_to_ten_buttons() {
        let bs: Vec<serde_json::Value> = (0..10).map(|i| serde_json::json!({"key": format!("b{i}"), "label": format!("Item {i}")})).collect();
        let j = serde_json::json!({"side": "lw", "title": "Options", "text": "Choose what to do next.", "buttons": bs});
        let mut s = State::new(ScreenData::parse("msgbox", &j).unwrap());
        assert_eq!(labels(&s).len(), 10);
        assert_eq!(labels(&s)[9], "Item 9");
        s.use_point("b7");
        assert_eq!(s.outcome, Some(Outcome::Ok("b7")));
        let mut k = j.clone();
        k["buttons"].as_array_mut().unwrap().push(serde_json::json!({"key": "b10", "label": "Eleven"}));
        assert!(ScreenData::parse("msgbox", &k).is_err(), "eleven buttons");
    }

    #[test]
    fn a_message_box_starts_on_its_default_button() {
        let j = serde_json::json!({"side": "raf", "title": "Flying", "text": "Flying 43 Squadron, Hurricane 1A.", "default": "b0", "buttons": [{"key": "b0", "label": "Fly"}, {"key": "b1", "label": "Choose the seat"}, {"key": "b2", "label": "Back"}]});
        let s = State::new(ScreenData::parse("msgbox", &j).unwrap());
        assert_eq!(s.cur, Cur::Btn(0));
        let mut k = j.clone();
        k.as_object_mut().unwrap().remove("default");
        assert_eq!(State::new(ScreenData::parse("msgbox", &k).unwrap()).cur, Cur::Btn(2), "no default: the last (Back)");
        k["default"] = serde_json::json!("b7");
        assert!(ScreenData::parse("msgbox", &k).is_err());
    }

    #[test]
    fn the_window_opens_the_commanders_directives_on_issue() {
        for n in ["rafdirectives", "lwdirectives"] {
            let mut s = form(n, n);
            s.primary_first();
            assert_eq!(s.cur, Cur::Btn(0), "{n}");
            let b = &s.buttons()[0];
            assert!(format!("{}{}{}", b.pre, b.mn, b.post).starts_with("Issue"), "{n}: {}{}{}", b.pre, b.mn, b.post);
            s.nav("up");
            assert!(matches!(s.cur, Cur::Row(_)), "{n}: up reaches the rows");
        }
        let mut p = form("rafdirectives", "rafdirectives_pilot");
        let before = p.cur.clone();
        p.primary_first();
        assert_eq!(p.cur, before, "a pilot's read-only plan is not moved");
    }

    #[test]
    fn pilot_directives_are_read_only() {
        let mut s = form("rafdirectives", "rafdirectives_pilot");
        assert_eq!(s.cur, Cur::Btn(0), "no row cursor in a read-only form: it starts on OK");
        assert!(!s.is_editable_form());
        s.nav("up");
        assert_eq!(s.cur, Cur::Row(1), "up reaches the rows so they can be read by scrolling");
        s.nav("down");
        assert_eq!(s.cur, Cur::Row(2), "and in a read-only form the cursor stops on every row, as it must to scroll");
        let before = s.form.clone();
        s.nav("left");
        s.nav("right");
        s.use_point("row:1");
        s.use_point("row:2");
        assert_eq!(s.form, before, "nothing changes in Pilot mode");
        assert_eq!(s.buttons().iter().map(|b| b.id).collect::<Vec<_>>(), ["ok"]);
        s.letter('o');
        assert_eq!(s.outcome, Some(Outcome::Ok("ok")));
        assert!(s.reply_extra().is_empty());
    }

    #[test]
    fn a_readonly_row_does_not_change_in_commander_mode() {
        let mut d = sample("rafdirectives").unwrap();
        d["sections"][0]["rows"][1]["readonly"] = json!(true);
        let mut s = State::new(ScreenData::parse("rafdirectives", &d).unwrap());
        s.nav("down");
        s.nav("right");
        assert_eq!(s.form_row(2).unwrap().text(), "6 aircraft");
        s.letter('i');
        assert!(!s.reply_extra()["settings"].as_object().unwrap().contains_key("rest_avail"), "and it is not sent back");
    }

    #[test]
    fn the_intercept_offer_has_four_actions_and_the_dont_ask_flag() {
        let mut s = form("intercept", "intercept");
        assert_eq!(s.cur, Cur::Btn(0));
        assert_eq!(s.buttons().iter().map(|b| b.mn).collect::<Vec<_>>(), ["I", "F", "T", "D"]);
        for (c, want) in [('i', "ok"), ('f', "fly"), ('t', "task"), ('d', "decline")] {
            let mut s = form("intercept", "intercept");
            assert!(s.letter(c));
            assert_eq!(s.outcome, Some(Outcome::Ok(want)), "{c}");
            assert_eq!(s.reply_extra()["dontshow"], json!(false));
        }
        s.nav("up");
        let Cur::Row(i) = s.cur else { panic!("{:?}", s.cur) };
        assert_eq!(s.form_row(i).unwrap().key, "dontshow", "the info rows are skipped: the flag is the only row to stop on");
        s.nav("right");
        s.nav("down");
        assert_eq!(s.cur, Cur::Btn(0));
        s.nav("right");
        s.nav("right");
        s.nav("right");
        s.nav("right");
        s.nav("right");
        assert_eq!(s.cur, Cur::Btn(3), "the right end is Decline (CAMPWIN-4: no game's own screen)");
        s.letter('d');
        assert_eq!(s.outcome, Some(Outcome::Ok("decline")));
        assert_eq!(s.reply_extra()["dontshow"], json!(true));
    }

    #[test]
    fn the_intercept_countdown_runs_down_in_whole_seconds() {
        let mut s = form("intercept", "intercept");
        let t0 = s.opened;
        assert_eq!(s.left(t0), 60);
        assert_eq!(s.left(t0 + std::time::Duration::from_secs(13)), 47);
        assert_eq!(s.left(t0 + std::time::Duration::from_secs(600)), 0, "never below zero");
        assert!(!s.tick(t0));
        assert!(s.tick(t0 + std::time::Duration::from_millis(2100)));
        assert_eq!(s.shown_left, 58);
        assert!(!s.tick(t0 + std::time::Duration::from_millis(2500)), "the same second: no redraw");
    }

    #[test]
    fn fit_keeps_the_directives_cursor_and_its_section_title_in_view() {
        let mut s = form("lwdirectives", "lwdirectives");
        s.fit(6);
        for _ in 0..40 {
            s.nav("down");
        }
        s.fit(6);
        let Cur::Row(i) = s.cur else { panic!() };
        assert!(i >= s.first && i < s.first + 6, "cursor {i} in {}..{}", s.first, s.first + 6);
        for _ in 0..60 {
            s.nav("up");
        }
        s.fit(6);
        assert_eq!(s.first, 0);
    }

    #[test]
    fn the_intercept_offers_line_is_the_body_not_a_row_and_a_long_form_says_where_the_cursor_is() {
        let s = form("intercept", "intercept");
        let (t, b) = s.body().unwrap();
        assert_eq!(t, "Raid 042");
        assert!(b.starts_with("Raid 042: a large raid"));
        assert_eq!(s.form.len(), 2, "the time left and the flag");
        let s = form("lwdirectives", "lwdirectives");
        assert!(s.info().ends_with("[row 1 of 84]"), "{}", s.info());
        let mut s = form("lwdirectives", "lwdirectives");
        s.nav("down");
        assert!(s.info().contains("[row 2 of 84]"));
        let p = form("lwdirectives", "lwdirectives_pilot");
        assert!(!p.info().contains("[row"), "no cursor row in a read-only form until it is moved onto");
    }

    #[test]
    fn the_briefing_walks_units_and_seats() {
        let mut s = st("briefing");
        assert_eq!(s.cur, Cur::Msg(0), "it starts on the unit list");
        assert_eq!(s.buttons().iter().map(|b| b.label()).collect::<Vec<_>>(), ["Fly", "Sim Config", "Back"]);
        assert_eq!(s.body().unwrap().0, "56 Squadron");
        assert!(s.body().unwrap().1.contains(">  1. Flt Lt Smith   <- your seat"), "{}", s.body().unwrap().1);
        s.nav("right");
        s.nav("right");
        assert_eq!(s.seat, 2);
        s.nav("right");
        assert_eq!(s.seat, 0, "the seat wraps");
        s.nav("left");
        assert_eq!(s.seat, 2);
        s.nav("down");
        assert_eq!((s.selected, s.seat), (1, 2), "the seat stays when the next unit has as many slots");
        assert_eq!(s.body().unwrap().0, "74 Squadron");
        assert!(s.info().contains("Your seat: 3 of 3"));
        s.use_point("ok");
        assert_eq!(s.outcome, Some(Outcome::Ok("fly")));
        let x = s.reply_extra();
        assert_eq!((x["unit"].clone(), x["seat"].clone()), (json!(1), json!(2)));
        let mut s = st("briefing");
        assert!(s.letter('s') && s.outcome == Some(Outcome::Ok("config")), "Alt+S is Sim Config");
        let mut s = st("briefing");
        assert!(s.letter('b') && s.outcome == Some(Outcome::Ok("back")));
        let mut s = st("briefing");
        s.use_point("msg:2");
        assert_eq!((s.selected, s.cur.clone()), (2, Cur::Btn(0)), "a click selects the unit and rests on Fly");
    }

    #[test]
    fn a_seat_past_the_next_units_slots_is_pulled_back() {
        let mut d = sample("briefing").unwrap();
        d["units"][1]["slots"] = json!(["Sqn Ldr Malan"]);
        let mut s = State::new(ScreenData::parse("briefing", &d).unwrap());
        s.nav("right");
        s.nav("right");
        s.nav("down");
        assert_eq!((s.selected, s.seat), (1, 0));
    }

    #[test]
    fn the_plan_has_a_header_its_rows_and_scrolls_by_the_dpad() {
        let mut s = st("planresults");
        assert_eq!(s.header().unwrap()[..2], ["Size".to_string(), "Target".to_string()]);
        assert_eq!(s.count(), 4);
        assert_eq!(s.data_rows()[2].cols[1], "Convoy CW 9, off Dover");
        assert_eq!(s.buttons().iter().map(|b| b.id).collect::<Vec<_>>(), ["ok", "back"]);
        assert!(s.letter('b') && s.outcome == Some(Outcome::Ok("back")));
        let mut s = st("planresults");
        assert!(s.letter('o') && s.outcome == Some(Outcome::Ok("ok")));
        let rows: Vec<Value> = (0..30).map(|i| json!([format!("{i}"), format!("Target {i}")])).collect();
        let mut d = sample("planresults").unwrap();
        d["rows"] = Value::Array(rows);
        let mut s = State::new(ScreenData::parse("planresults", &d).unwrap());
        s.fit(8);
        assert!(s.nav("down") && s.first == 1);
        s.fit(8);
        for _ in 0..40 {
            s.nav("down");
        }
        assert_eq!(s.first, 22, "stops at the last page");
        assert!(s.info().contains("rows 23-30 of 30"), "{}", s.info());
        s.nav("up");
        assert_eq!(s.first, 21);
        let mut d = sample("planresults").unwrap();
        d["rows"] = json!([]);
        d["note"] = json!("Nothing to launch.");
        let e = State::new(ScreenData::parse("planresults", &d).unwrap());
        assert!(e.header().is_none(), "no table header over nothing");
        assert_eq!(e.data_rows().len(), 1, "one line says so, in the table's place");
        assert_eq!(e.data_rows()[0].cols[0], "Nothing to launch.");
        d["note"] = json!("");
        assert_eq!(State::new(ScreenData::parse("planresults", &d).unwrap()).data_rows()[0].cols[0], "Nothing was planned.");
    }

    #[test]
    fn the_campaign_debrief_answers_map() {
        let mut s = st("campdebrief");
        assert_eq!(s.count(), 13, "the report's rows and the Log Book's (item 35)");
        assert!(s.sub().starts_with("15 August 1940"));
        assert!(s.info().contains("map"));
        s.use_point("ok");
        assert_eq!(s.outcome, Some(Outcome::Ok("map")));
        assert_eq!(s.data.name(), "campdebrief");
    }

    #[test]
    fn a_table_screen_walks_its_zones_sorts_by_a_column_and_sends_events() {
        let mut s = st("squadlist");
        let ev = |s: &mut State| std::mem::take(&mut s.events);
        assert_eq!(s.view.zone, Zone::Rows);
        assert_eq!(s.view.row, Some(0));
        s.nav("up");
        assert_eq!(s.view.zone, Zone::Header);
        s.nav("right");
        s.nav("right");
        s.use_point(&s.point_id());
        assert_eq!(s.view.sort, Some((2, false)));
        let ScreenData::Table(t) = &s.data else { panic!() };
        assert_eq!(t.ordered(&s.view)[0].cells[2], "Biggin Hill");
        s.use_point("col:2");
        assert_eq!(s.view.sort, Some((2, true)));
        assert_eq!(t_first_cell(&s), "213", "reversed: Tangmere is the last base");
        s.use_point("col:2");
        assert_eq!(s.view.sort, None);
        s.use_point("col:5");
        assert_eq!(t_first_cell(&s), "615", "9 and 7 aircraft sort below 14");
        s.nav("up");
        assert_eq!(s.view.zone, Zone::Filters);
        s.use_point(&s.point_id());
        assert_eq!(ev(&mut s), vec![json!({"kind": "filter", "key": "ac", "value": 0})]);
        s.nav("right");
        assert_eq!(s.point_id(), "filt:1");
        assert!(s.t_shoulder(-1));
        assert_eq!(ev(&mut s), vec![json!({"kind": "filter", "key": "group", "value": 4})]);
        s.nav("down");
        s.nav("down");
        assert_eq!(s.view.zone, Zone::Rows);
        let id = s.view.row.unwrap();
        s.use_point(&s.point_id());
        assert_eq!(ev(&mut s), vec![json!({"kind": "open", "id": id})]);
        s.use_point("close");
        assert_eq!(s.outcome, Some(Outcome::Ok("close")));
    }

    fn t_first_cell(s: &State) -> String {
        let ScreenData::Table(t) = &s.data else { panic!() };
        t.ordered(&s.view)[0].cells[0].clone()
    }

    #[test]
    fn bases_tabs_dossier_and_back() {
        let mut s = st("bases");
        let ScreenData::Table(t) = &s.data else { panic!() };
        assert_eq!(t.tab, 1, "the sample shows 11 Group first");
        s.nav("up");
        s.nav("up");
        assert_eq!(s.view.zone, Zone::Tabs);
        s.nav("left");
        assert_eq!(std::mem::take(&mut s.events), vec![json!({"kind": "tab", "index": 0})]);
        assert_eq!(s.view.row, Some(1), "a new tab starts on its first row");
        s.nav("down");
        s.nav("down");
        assert_eq!(s.view.zone, Zone::Rows);
        s.use_point(&s.point_id());
        assert!(s.view.dossier && s.events.is_empty(), "a read-only table opens the dossier in the screen");
        assert!(s.body().unwrap().0.contains("Filton") && s.body().unwrap().1.contains("87 Squadron"), "{:?}", s.body());
        s.back();
        assert!(!s.view.dossier && s.outcome.is_none(), "B goes one level back first");
        s.back();
        assert_eq!(s.outcome, Some(Outcome::Ok("close")), "then B closes");
    }

    #[test]
    fn an_update_keeps_the_sort_the_cursor_row_and_the_form_row() {
        let mut s = st("squadlist");
        s.use_point("col:5");
        s.use_point("trow:7");
        let mut d = sample("squadlist").unwrap();
        d["tabs"][0]["rows"].as_array_mut().unwrap().remove(0);
        d["filters"][0]["value"] = json!(1);
        s.update(ScreenData::parse("squadlist", &d).unwrap());
        assert_eq!(s.view.sort, Some((5, false)));
        assert_eq!(s.view.row, Some(7));
        let ScreenData::Table(t) = &s.data else { panic!() };
        assert_eq!((t.filters[0].value, t.cur_tab().rows.len()), (1, 13));
        let mut d = sample("squadlist").unwrap();
        d["tabs"][0]["rows"] = json!([]);
        s.update(ScreenData::parse("squadlist", &d).unwrap());
        assert_eq!((s.view.row, s.view.zone), (None, Zone::Header));
        let mut f = st("squadrondetails");
        assert_eq!(f.cur, Cur::Row(f.row));
        f.nav("down");
        f.nav("right");
        assert_eq!(std::mem::take(&mut f.events), vec![json!({"kind": "set", "key": "group", "value": 2})]);
        let mut d = sample("squadrondetails").unwrap();
        d["sections"][1]["rows"][2]["value"] = json!(2);
        f.update(ScreenData::parse("squadrondetails", &d).unwrap());
        assert_eq!(f.form_row(match f.cur { Cur::Row(i) => i, _ => 99 }).unwrap().key, "group");
    }
    fn st_as(n: &str, sample_name: &str) -> State {
        State::new(ScreenData::parse(n, &sample(sample_name).unwrap()).unwrap())
    }

    #[test]
    fn weather_is_read_only_every_value_shown_and_esc_closes() {
        let mut s = st("weather");
        assert_eq!(s.heading(), "Combat Flight Sim 1940: Weather");
        assert!(s.sub().starts_with("24 August 1940   Luftwaffe   5 rows"), "{}", s.sub());
        let b: Vec<&str> = s.buttons().iter().map(|b| b.id).collect();
        assert_eq!(b, vec!["close"], "no open, no dossier: only Close");
        let ScreenData::Table(t) = &s.data else { panic!() };
        let cells: Vec<String> = t.cur_tab().rows.iter().map(|r| r.cells.join("=")).collect();
        for want in ["Conditions=Overcast", "Temperature, C=15", "Pressure, mb=998", "Cloud base, layer 1 (cover)=4700ft (4/8)", "Cloud base, layer 2 (cover)=24700ft (4/8)"] {
            assert!(cells.iter().any(|c| c == want), "{want} in {cells:?}");
        }
        s.use_point(&s.point_id());
        assert!(s.events.is_empty() && !s.view.dossier, "Enter on a row does nothing to BoB");
        s.use_point("col:0");
        assert_eq!(t_first_cell(&s), "Cloud base, layer 1 (cover)", "the columns sort");
        s.back();
        assert_eq!(s.outcome, Some(Outcome::Ok("close")));
    }

    #[test]
    fn logbook_opens_the_combat_report_of_the_cursor_flight() {
        let mut s = st("logbook");
        assert_eq!(s.heading(), "Combat Flight Sim 1940: Log Book");
        let b: Vec<String> = s.buttons().iter().map(|b| b.label()).collect();
        assert_eq!(b, vec!["Open the combat report", "Close"]);
        s.nav("down");
        assert_eq!(s.view.row, Some(2));
        assert!(s.letter('o'));
        assert_eq!(std::mem::take(&mut s.events), vec![json!({"kind": "open", "id": 2})]);
        s.use_point("col:5");
        s.use_point("col:5");
        assert_eq!(t_first_cell(&s), "25 August 1940", "claims sort as numbers, largest first");
        assert!(s.info().contains("Pilot: Bob"), "{}", s.info());
        let mut d = sample("logbook").unwrap();
        d["tabs"][0]["rows"] = json!([]);
        let e = State::new(ScreenData::parse("logbook", &d).unwrap());
        assert!(e.info().starts_with("Nothing to show yet.   Pilot: Bob."), "{}", e.info());
        assert_eq!(e.buttons().iter().map(|b| b.id).collect::<Vec<_>>(), vec!["close"]);
    }

    #[test]
    fn targetlist_tabs_details_and_authorize_only_when_offered() {
        let mut s = st("targetlist");
        assert_eq!(s.heading(), "Combat Flight Sim 1940: Target List");
        let b: Vec<String> = s.buttons().iter().map(|b| b.label()).collect();
        assert_eq!(b, vec!["Details", "Authorize a raid", "Close"]);
        s.nav("down");
        assert!(s.letter('a'));
        assert_eq!(std::mem::take(&mut s.events), vec![json!({"kind": "action", "key": "authorize", "id": 1202})]);
        assert!(s.letter('d'));
        assert_eq!(std::mem::take(&mut s.events), vec![json!({"kind": "open", "id": 1202})]);
        s.use_point("tabsel:2");
        assert_eq!(std::mem::take(&mut s.events), vec![json!({"kind": "tab", "index": 2})]);
        assert_eq!(t_first_cell(&s), "Ventnor CH");
        s.use_point("tabsel:3");
        s.events.clear();
        assert!(!s.letter('a') || s.events.is_empty(), "an empty tab authorizes nothing");
        let mut r = st_as("targetlist", "targetlist_raf");
        let b: Vec<String> = r.buttons().iter().map(|b| b.label()).collect();
        assert_eq!(b, vec!["Details", "Close"]);
        assert!(!r.letter('a'));
        let mut bad = sample("targetlist").unwrap();
        bad["actions"] = json!([{"key": "delete", "label": "Delete"}]);
        assert!(ScreenData::parse("targetlist", &bad).unwrap_err().contains("delete"));
        r.back();
        assert_eq!(r.outcome, Some(Outcome::Ok("close")));
    }

    fn labels(s: &State) -> Vec<String> {
        s.buttons().iter().map(|b| b.label()).collect()
    }

    #[test]
    fn missionfolder_buttons_follow_the_cursor_row_and_send_the_folders_own_buttons() {
        let mut s = st("missionfolder");
        assert_eq!(s.heading(), "Combat Flight Sim 1940: Mission Folder");
        let ScreenData::Table(t) = &s.data else { panic!() };
        assert_eq!(t.filters.len(), 7, "Strike, Escort, Sweep, Recon, Planned, Active, Complete");
        assert_eq!(t.cur_tab().columns.len(), 9);
        assert_eq!(s.view.row, Some(1));
        assert_eq!(labels(&s), vec!["Show on map", "Frag", "Intell", "Route", "Gruppe", "Close"]);
        assert!(!s.letter('d'), "no Delete for an airborne raid");
        assert!(s.letter('m'));
        assert_eq!(std::mem::take(&mut s.events), vec![json!({"kind": "open", "id": 1})]);
        assert!(s.letter('f'));
        assert_eq!(std::mem::take(&mut s.events), vec![json!({"kind": "action", "key": "frag", "id": 1})]);
        s.use_point("trow:3");
        s.events.clear();
        assert_eq!(labels(&s), vec!["Show on map", "Intell", "Route", "Task", "Delete", "Gruppe", "Close"]);
        assert!(!s.letter('f'));
        assert!(s.letter('d'));
        assert_eq!(std::mem::take(&mut s.events), vec![json!({"kind": "action", "key": "delete", "id": 3})]);
        assert!(s.letter('g'));
        assert_eq!(std::mem::take(&mut s.events), vec![json!({"kind": "action", "key": "gruppe", "id": 3})]);
        s.use_point("filt:6");
        assert_eq!(std::mem::take(&mut s.events), vec![json!({"kind": "filter", "key": "complete", "value": 1})]);
        let mut r = st_as("missionfolder", "missionfolder_raf");
        assert_eq!(labels(&r), vec!["Show on map", "Frag", "Intell", "Route", "Revector", "Return to base", "Squadron", "Close"]);
        assert!(r.letter('b'));
        assert_eq!(std::mem::take(&mut r.events), vec![json!({"kind": "action", "key": "rtb", "id": 1})]);
        r.use_point("trow:2");
        r.events.clear();
        assert_eq!(labels(&r), vec!["Show on map", "Intell", "Route", "Task", "Delete", "Squadron", "Close"]);
        let mut bad = sample("missionfolder").unwrap();
        bad["tabs"][0]["rows"][0]["acts"] = json!(["respond"]);
        assert!(ScreenData::parse("missionfolder", &bad).unwrap_err().contains("respond"));
        r.back();
        assert_eq!(r.outcome, Some(Outcome::Ok("close")));
    }

    #[test]
    fn hostiles_twelve_columns_and_the_lists_own_buttons() {
        let mut s = st("hostiles");
        assert_eq!(s.heading(), "Combat Flight Sim 1940: Hostiles List");
        let ScreenData::Table(t) = &s.data else { panic!() };
        assert_eq!(t.cur_tab().columns.len(), 12);
        assert_eq!(t.cur_tab().rows[1].cells[6], "Light Damage", "the damage picture in words");
        assert_eq!(labels(&s), vec!["Show on map", "Authorize", "Assign patrol", "Intell", "Close"]);
        assert!(!s.letter('f'), "no squadron answers raid 1: no Mission folder");
        assert!(s.letter('p'));
        assert_eq!(std::mem::take(&mut s.events), vec![json!({"kind": "action", "key": "patrol", "id": 1})]);
        s.use_point("trow:2");
        s.events.clear();
        assert!(s.letter('f'));
        assert_eq!(std::mem::take(&mut s.events), vec![json!({"kind": "action", "key": "missionfolder", "id": 2})]);
        assert!(s.letter('a'));
        assert_eq!(std::mem::take(&mut s.events), vec![json!({"kind": "action", "key": "respond", "id": 2})]);
        s.use_point("col:4");
        assert_eq!(t_first_cell(&s), "R003", "altitude sorts as a number");
    }

    #[test]
    fn review_five_read_only_tabs() {
        let mut s = st("review");
        assert_eq!(s.heading(), "Combat Flight Sim 1940: Review");
        let ScreenData::Table(t) = &s.data else { panic!() };
        let tabs: Vec<&str> = t.tabs.iter().map(|t| t.name.as_str()).collect();
        assert_eq!(tabs, vec!["Strength", "Aircraft", "Targets", "Claims", "Enemy"]);
        assert_eq!(labels(&s), vec!["Close"]);
        s.use_point(&s.point_id());
        assert!(s.events.is_empty(), "a row opens nothing");
        s.use_point("tabsel:2");
        assert_eq!(std::mem::take(&mut s.events), vec![json!({"kind": "tab", "index": 2})]);
        assert_eq!(t_first_cell(&s), "RDF (CH)");
        let r = st_as("review", "review_raf");
        let ScreenData::Table(t) = &r.data else { panic!() };
        assert_eq!(t.tabs[2].name, "Assets");
    }

    #[test]
    fn acalloc_changes_go_out_as_set_events() {
        let mut s = st("acalloc");
        assert_eq!(s.heading(), "Combat Flight Sim 1940: Aircraft Allocation");
        assert!(s.sub().contains("Changes apply at once"), "{}", s.sub());
        assert_eq!(labels(&s), vec!["Close"]);
        assert_eq!(s.cur, Cur::Row(s.row));
        assert_eq!(s.form_row(s.row).unwrap().key, "recipient_0", "the cursor starts on the first change");
        s.nav("right");
        assert_eq!(std::mem::take(&mut s.events), vec![json!({"kind": "set", "key": "recipient_0", "value": 1})]);
        s.nav("down");
        s.nav("right");
        assert_eq!(std::mem::take(&mut s.events), vec![json!({"kind": "set", "key": "required_0", "value": 11})]);
        s.back();
        assert_eq!(s.outcome, Some(Outcome::Ok("close")));
        let l = st_as("acalloc", "acalloc_lw");
        assert_eq!(l.form_row(l.row).unwrap().label, "Gruppe");
    }

    #[test]
    fn zoomlevel_choices_go_out_as_set_events() {
        let mut s = st("zoomlevel");
        assert_eq!(s.heading(), "Combat Flight Sim 1940: Zoom Level");
        assert_eq!(s.form_row(s.row).unwrap().key, "defaultzoom");
        s.nav("right");
        assert_eq!(std::mem::take(&mut s.events), vec![json!({"kind": "set", "key": "defaultzoom", "value": 3})]);
        s.nav("down");
        s.nav("left");
        assert_eq!(std::mem::take(&mut s.events), vec![json!({"kind": "set", "key": "secondzoom", "value": 5})]);
        assert_eq!(s.buttons().iter().map(|b| b.id).collect::<Vec<_>>(), ["close"]);
        assert_eq!(ScreenData::parse("zoomlevel", &sample("zoomlevel").unwrap()).unwrap().name(), "zoomlevel");
    }

    #[test]
    fn mapfilter_ticks_and_plots_go_out_as_set_events() {
        let mut s = st("mapfilter");
        assert_eq!(s.heading(), "Combat Flight Sim 1940: Map Filter");
        assert_eq!(s.form_row(s.row).unwrap().key, "operational");
        s.nav("right");
        assert_eq!(std::mem::take(&mut s.events), vec![json!({"kind": "set", "key": "operational", "value": false})]);
        let ScreenData::Directives(d) = &s.data else { panic!() };
        let n: usize = d.sections.iter().map(|x| x.rows.len()).sum();
        assert_eq!(n, 33, "28 target ticks, 4 aircraft ticks and the plots");
        assert_eq!(ScreenData::parse("mapfilter", &sample("mapfilter").unwrap()).unwrap().name(), "mapfilter");
        assert_eq!(ScreenData::parse("acalloc", &sample("acalloc").unwrap()).unwrap().name(), "acalloc");
    }

    #[test]
    fn loadsave_new_row_saves_overwrite_asks_first_and_load_loads() {
        let mut s = st("loadsave");
        assert_eq!(s.heading(), "Combat Flight Sim 1940: Load or save the campaign");
        assert_eq!(s.view.row, Some(0));
        assert_eq!(labels(&s), vec!["Save", "Close"]);
        assert!(!s.letter('l') && !s.letter('w'), "the new row cannot be loaded or overwritten");
        assert!(s.letter('s'));
        assert_eq!(std::mem::take(&mut s.events), vec![json!({"kind": "action", "key": "save", "id": 0})]);
        s.nav("down");
        assert_eq!(s.view.row, Some(1));
        assert_eq!(labels(&s), vec!["Load", "Overwrite", "Close"]);
        assert!(s.letter('w'));
        assert!(s.events.is_empty(), "the first press only asks");
        assert!(s.info().starts_with("Save over \"Auto Save\"? Press Overwrite again"), "{}", s.info());
        s.back();
        assert!(s.confirm.is_none() && s.outcome.is_none(), "Esc drops the question and the screen stays");
        assert!(s.letter('w') && s.letter('w'));
        assert_eq!(std::mem::take(&mut s.events), vec![json!({"kind": "action", "key": "overwrite", "id": 1})]);
        assert!(s.letter('w'));
        s.nav("down");
        assert!(s.letter('w'));
        assert!(s.events.is_empty(), "the question was dropped by the move: this press asks again ({:?})", s.events);
        s.nav("up");
        assert!(s.letter('l'));
        assert_eq!(std::mem::take(&mut s.events), vec![json!({"kind": "action", "key": "load", "id": 1})]);
        let mut bad = sample("loadsave").unwrap();
        bad["buttons"] = json!([{"key": "pause"}]);
        assert!(ScreenData::parse("loadsave", &bad).unwrap_err().contains("pause"));
        assert_eq!(ScreenData::parse("loadsave", &sample("loadsave_raf").unwrap()).unwrap().name(), "loadsave");
    }

    #[test]
    fn the_map_menu_sends_a_command_from_its_row_or_its_alt_letter_on_either_side() {
        let mut s = st("strip");
        assert_eq!(s.heading(), "Combat Flight Sim 1940: Map menu");
        let t = s.tbl().unwrap();
        assert_eq!(t.tabs.iter().map(|x| x.name.as_str()).collect::<Vec<_>>(), ["Commands", "Messages"]);
        assert_eq!(t.commands.len(), 15, "the Luftwaffe menu: no Hostiles list");
        s.use_point("open");
        assert_eq!(std::mem::take(&mut s.events), vec![json!({"kind": "command", "key": "acalloc"})]);
        s.use_point("tabsel:1");
        let _ = std::mem::take(&mut s.events);
        assert!(s.letter('w'));
        assert_eq!(std::mem::take(&mut s.events), vec![json!({"kind": "command", "key": "weather"})]);
        assert!(s.letter('p'));
        assert_eq!(std::mem::take(&mut s.events), vec![json!({"kind": "button", "key": "pause"})]);
        assert!(!s.letter('h'), "the Luftwaffe has no Hostiles list");
        let mut r = st_as("strip", "strip_raf");
        assert!(r.letter('h'));
        assert_eq!(std::mem::take(&mut r.events), vec![json!({"kind": "command", "key": "hostiles"})]);
        for (k, v) in [("mn", json!("P")), ("id", json!(5000)), ("mn", json!("ab"))] {
            let mut d = sample("strip").unwrap();
            d["commands"][0][k] = v;
            assert!(ScreenData::parse("strip", &d).is_err(), "{k}");
        }
        let mut w = sample("weather").unwrap();
        w["commands"] = json!([{"key": "x", "mn": "x", "id": 1}]);
        assert!(ScreenData::parse("weather", &w).is_err());
    }

    #[test]
    fn strip_rows_open_their_message_and_the_tape_buttons_send_button_events() {
        let mut s = st("strip");
        s.use_point("tabsel:1");
        let _ = std::mem::take(&mut s.events);
        assert!(s.sub().starts_with("24 August 1940 09:23   x20, fast forward"), "{}", s.sub());
        assert_eq!(labels(&s), vec!["Open", "Pause", "Play", "Fast forward", "Time controls", "Close"]);
        for (c, k) in [('p', "pause"), ('l', "play"), ('f', "fastforward"), ('t', "timecontrol")] {
            assert!(s.letter(c), "{c}");
            assert_eq!(std::mem::take(&mut s.events), vec![json!({"kind": "button", "key": k})], "{c}");
            assert!(s.outcome.is_none(), "{k} keeps the strip open");
        }
        assert!(s.letter('o'));
        assert_eq!(std::mem::take(&mut s.events), vec![json!({"kind": "open", "id": 7})], "newest first: the top row");
        let mut d = sample("strip").unwrap();
        d["tabs"][1]["rows"] = json!([]);
        d["tab"] = json!(1);
        s.update(ScreenData::parse("strip", &d).unwrap());
        assert_eq!(labels(&s), vec!["Pause", "Play", "Fast forward", "Time controls", "Close"]);
        assert!(s.letter('p'));
        assert_eq!(std::mem::take(&mut s.events), vec![json!({"kind": "button", "key": "pause"})]);
    }

    #[test]
    fn squadron_details_dossier_buttons_and_bases_row_buttons() {
        let mut f = st("squadrondetails");
        assert_eq!(labels(&f), vec!["Squadron diary", "Airfield", "Close"]);
        f.use_point("sqdiary");
        f.use_point("airfield");
        assert_eq!(std::mem::take(&mut f.events), vec![json!({"kind": "button", "key": "sqdiary"}), json!({"kind": "button", "key": "airfield"})]);
        assert!(f.outcome.is_none());
        let mut d = sample("bases").unwrap();
        d["actions"] = json!([{"key": "tote", "label": "Tote board"}, {"key": "afdossier", "label": "Dossier"}]);
        let mut b = State::new(ScreenData::parse("bases", &d).unwrap());
        assert_eq!(labels(&b), vec!["Dossier", "Tote board", "Game's airfield dossier", "Close"]);
        let id = b.view.row.unwrap();
        assert!(b.letter('t') && b.letter('g'));
        assert_eq!(std::mem::take(&mut b.events), vec![json!({"kind": "action", "key": "tote", "id": id}), json!({"kind": "action", "key": "afdossier", "id": id})]);
        assert!(b.outcome.is_none());
    }

    #[test]
    fn dossier_buttons_element_and_squadron_go_out_as_events() {
        let mut s = st("dossier");
        assert_eq!(s.heading(), "Combat Flight Sim 1940: Tangmere AF");
        assert_eq!(labels(&s), vec!["Centre", "Zoom", "Photo", "Authorize a raid", "Close"]);
        assert_eq!(s.form_row(s.row).unwrap().key, "element");
        s.nav("right");
        assert_eq!(std::mem::take(&mut s.events), vec![json!({"kind": "set", "key": "element", "value": 1})]);
        for (c, k) in [('n', "centre"), ('z', "zoom"), ('p', "photo"), ('a', "raid")] {
            assert!(s.letter(c), "{c}");
            assert_eq!(std::mem::take(&mut s.events), vec![json!({"kind": "button", "key": k})]);
        }
        assert!(s.outcome.is_none(), "a button keeps the dossier open");
        let mut r = st_as("dossier", "dossier_raf");
        assert_eq!(labels(&r), vec!["Centre", "Photo", "Patrol", "Close"]);
        assert_eq!(r.form_row(r.row).unwrap().key, "squadron");
        r.nav("right");
        assert_eq!(std::mem::take(&mut r.events), vec![json!({"kind": "set", "key": "squadron", "value": 1})]);
        let mut bad = sample("dossier").unwrap();
        bad["buttons"] = json!([{"key": "pause"}]);
        assert!(ScreenData::parse("dossier", &bad).is_err());
        let mut w = sample("weather").unwrap();
        w["buttons"] = json!([{"key": "centre"}]);
        assert!(ScreenData::parse("weather", &w).is_err());
    }

    #[test]
    fn the_map_overview_moves_its_box_by_click_and_keys_and_esc_closes() {
        let mut s = st("thumbnail");
        assert_eq!(s.point_id(), THUMB);
        assert_eq!(labels(&s), vec!["Close"]);
        s.thumb_point(10, 20);
        s.thumb_point(-5, 900);
        assert_eq!(std::mem::take(&mut s.events), vec![json!({"kind": "point", "x": 10, "y": 20}), json!({"kind": "point", "x": 0, "y": 191})]);
        let ScreenData::Thumbnail(t) = &s.data else { panic!() };
        assert_eq!(t.centre(), (0, 191));
        let mut s = st("thumbnail");
        for d in ["right", "down", "left", "up", "up"] {
            assert!(s.nav(d));
        }
        assert_eq!(std::mem::take(&mut s.events), vec![
            json!({"kind": "point", "x": 160, "y": 84}), json!({"kind": "point", "x": 160, "y": 108}),
            json!({"kind": "point", "x": 128, "y": 108}), json!({"kind": "point", "x": 128, "y": 84}), json!({"kind": "point", "x": 128, "y": 60})]);
        for _ in 0..20 {
            s.nav("left");
        }
        assert_eq!(s.events.last(), Some(&json!({"kind": "point", "x": 0, "y": 60})), "stops at the picture's edge");
        s.events.clear();
        s.use_point(THUMB);
        assert_eq!(s.events.len(), 1);
        s.update(ScreenData::parse("thumbnail", &sample("thumbnail").unwrap()).unwrap());
        let ScreenData::Thumbnail(t) = &s.data else { panic!() };
        assert_eq!(t.centre(), (128, 84), "BoB's box");
        assert!(s.outcome.is_none());
        s.back();
        assert_eq!(s.outcome, Some(Outcome::Ok("close")));
    }

    #[test]
    fn a_game_page_form_sends_its_items_as_events_and_closes_with_esc() {
        let mut s = st("pageform");
        assert_eq!(labels(&s), vec!["3D", "Sound", "Continue", "Close"]);
        assert_eq!(s.cur, Cur::Btn(2), "the default item");
        let id = s.point_id();
        s.use_point(&id);
        assert_eq!(std::mem::take(&mut s.events), vec![json!({"kind": "button", "key": "b7"})]);
        assert!(s.outcome.is_none());
        s.letter('s');
        assert_eq!(std::mem::take(&mut s.events), vec![json!({"kind": "button", "key": "b1"})]);
        s.nav("up");
        assert!(matches!(s.cur, Cur::Row(_)));
        s.nav("right");
        let ev = std::mem::take(&mut s.events);
        assert_eq!(ev.len(), 1);
        assert_eq!(ev[0]["kind"], "set");
        let mut j = sample("pageform").unwrap();
        j["buttons"] = json!([{"key": "b0", "label": "Continue"}, {"key": "b1", "label": "Cancel"}]);
        j["default"] = json!("b0");
        let mut c = State::new(ScreenData::parse("pageform", &j).unwrap());
        assert!(c.buttons().iter().take(2).all(|b| !b.mn.eq_ignore_ascii_case("c")), "{:?}", c.buttons());
        c.letter('c');
        assert_eq!(c.outcome, Some(Outcome::Ok("close")));
        let mut e = st("pageform");
        e.back();
        assert_eq!(e.outcome, Some(Outcome::Ok("close")));
    }

    #[test]
    fn the_waypoint_window_buttons_and_the_pickers() {
        let mut s = st("waypoint");
        assert_eq!(labels(&s), vec!["Previous waypoint", "Next waypoint", "Insert a waypoint after this one", "Delete this waypoint", "Centre the map on it", "Route", "Close"]);
        for (l, k) in [('p', "prev"), ('n', "next"), ('i', "insert"), ('d', "delete"), ('m', "centre"), ('r', "route")] {
            assert!(s.letter(l));
            assert_eq!(std::mem::take(&mut s.events), vec![json!({"kind": "button", "key": k})]);
        }
        assert!(s.outcome.is_none());
        let i = s.form.iter().position(|it| matches!(it, Item::Row(r) if r.key == "alt")).unwrap();
        s.use_point(&format!("row:{i}"));
        assert_eq!(std::mem::take(&mut s.events), vec![json!({"kind": "set", "key": "alt", "value": 6})]);
        let mut u = st("unitpick");
        assert_eq!(labels(&u), vec!["Choose this unit", "Cancel"]);
        u.use_point("open");
        assert_eq!(std::mem::take(&mut u.events), vec![json!({"kind": "open", "id": 1})]);
        u.back();
        assert_eq!(u.outcome, Some(Outcome::Ok("close")));
        let mut t = st("targetpick");
        assert_eq!(labels(&t), vec!["Choose this target", "Cancel"]);
        t.use_point("tabsel:1");
        assert_eq!(labels(&t), vec!["Choose this part", "Cancel"]);
        t.use_point("trow:102");
        assert_eq!(std::mem::take(&mut t.events), vec![json!({"kind": "tab", "index": 1}), json!({"kind": "open", "id": 102})]);
        let mut k = st("taskunits");
        assert_eq!(labels(&k), vec!["Pick", "Choose the target", "Close"]);
        k.letter('t');
        assert_eq!(std::mem::take(&mut k.events), vec![json!({"kind": "action", "key": "picktarget", "id": 1})]);
    }

    #[test]
    fn route_rows_open_their_waypoint_and_gamewin_shows_the_games_window() {
        let mut s = st("route");
        assert_eq!(s.heading(), "Combat Flight Sim 1940: Route");
        let t = s.tbl().unwrap();
        assert_eq!(t.tabs.len(), 5);
        assert_eq!(t.tab, 1, "the main route first, as the game's Route window");
        assert_eq!(labels(&s), vec!["Open the waypoint", "Insert after", "Apply this altitude to the whole route", "Centre on the map", "Close"]);
        s.use_point("open");
        assert_eq!(std::mem::take(&mut s.events), vec![json!({"kind": "open", "id": 1001})]);
        s.use_point("wpdelete");
        assert!(s.events.is_empty(), "the first waypoint cannot be deleted");
        s.letter('a');
        assert_eq!(std::mem::take(&mut s.events), vec![json!({"kind": "action", "key": "applyalt", "id": 1001})]);
        s.nav("down");
        assert_eq!(labels(&s), vec!["Open the waypoint", "Insert after", "Delete", "Apply this altitude to the whole route", "New dog-leg", "Centre on the map", "Close"]);
        s.letter('n');
        s.letter('m');
        s.letter('d');
        assert_eq!(std::mem::take(&mut s.events), vec![json!({"kind": "action", "key": "newdogleg", "id": 1002}), json!({"kind": "action", "key": "wpcentre", "id": 1002}), json!({"kind": "action", "key": "wpdelete", "id": 1002})]);
        assert!(s.outcome.is_none());
        assert_eq!(st_as("route", "route_raf").tbl().unwrap().tabs.len(), 3);
        let mut d = sample("logbook").unwrap();
        d["buttons"] = json!([{"key": "gamewin"}]);
        let mut l = State::new(ScreenData::parse("logbook", &d).unwrap());
        assert!(labels(&l).contains(&"Show the game's window".to_string()), "{:?}", labels(&l));
        assert!(l.letter('g'));
        assert_eq!(std::mem::take(&mut l.events), vec![json!({"kind": "button", "key": "gamewin"})]);
        let mut d = sample("loadsave").unwrap();
        d["buttons"] = json!([{"key": "gamewin"}]);
        assert!(ScreenData::parse("loadsave", &d).is_ok());
    }

    #[test]
    fn seat_list_is_the_ready_room() {
        let d = tables::sample("seatsroom").unwrap();
        let mut s = State::new(ScreenData::parse("seats", &d).unwrap());
        s.view.row = Some(2);
        assert_eq!(labels(&s), vec!["Take this seat", "Fly", "Chat", "Return to player", "Unassign me", "Leave the game"]);
        assert!(s.letter('r'));
        assert_eq!(std::mem::take(&mut s.events), vec![json!({"kind": "button", "key": "mine"})]);
        assert_eq!(s.view.row, Some(0), "Return to player: the cursor on the player's own seat");
        assert_eq!(labels(&s), vec!["Leave this seat", "Fly", "Chat", "Return to player", "Leave the game"], "on one's own seat Leave this seat is the Unassign");
        assert!(s.letter('c'));
        assert!(s.letter('g'));
        assert_eq!(std::mem::take(&mut s.events), vec![json!({"kind": "button", "key": "chat"}), json!({"kind": "button", "key": "leavegame"})]);
        assert!(s.outcome.is_none(), "no button ends the screen");
        if let ScreenData::Table(t) = &mut s.data {
            t.tab = 2;
        }
        s.update(ScreenData::parse("seats", &d).unwrap());
        assert!(matches!(&s.data, ScreenData::Table(t) if t.tab == 2), "the player's tab is kept");
        let ScreenData::Table(t) = &s.data else { unreachable!() };
        assert_eq!(t.tabs.iter().map(|t| t.name.as_str()).collect::<Vec<_>>(), ["Seats", "Players", "Chat"]);
    }

    #[test]
    fn seat_list_takes_a_free_seat_leaves_ones_own_and_the_host_flies() {
        let mut s = st("seats");
        s.view.row = Some(0);
        assert_eq!(labels(&s), vec!["Leave this seat", "Fly", "Close"]);
        s.view.row = Some(2);
        assert_eq!(labels(&s), vec!["Take this seat", "Fly", "Close"]);
        assert!(s.letter('t'));
        assert_eq!(std::mem::take(&mut s.events), vec![json!({"kind": "action", "key": "take", "id": 2})]);
        s.view.row = Some(3);
        assert_eq!(labels(&s), vec!["Fly", "Close"], "a seat another player holds offers nothing");
        assert!(s.letter('f'));
        assert_eq!(std::mem::take(&mut s.events), vec![json!({"kind": "button", "key": "flynow"})]);
        assert!(s.outcome.is_none());
        let mut d = sample("seats").unwrap();
        d.as_object_mut().unwrap().remove("buttons");
        let mut g = State::new(ScreenData::parse("seats", &d).unwrap());
        g.view.row = Some(4);
        assert_eq!(labels(&g), vec!["Take this seat", "Close"]);
        d["actions"] = json!([{"key": "tote", "label": "Tote board"}]);
        assert!(ScreenData::parse("seats", &d).is_err());
    }

    #[test]
    fn flight_panel_starts_on_fly_in_this_flight_and_b_goes_back() {
        assert_eq!(st("flight").sub(), "10 July 1940   RAF   Clicked on the map");
        let mut s = st("flight");
        assert_eq!(s.heading(), "Combat Flight Sim 1940: Flight F002");
        assert_eq!(labels(&s), vec!["Fly in this flight", "Mission Folder", "Close"]);
        assert_eq!(s.point_id(), "flyflight", "the cursor starts on Fly in this flight");
        s.use_point(&s.point_id());
        assert_eq!(std::mem::take(&mut s.events), vec![json!({"kind": "button", "key": "flyflight"})], "A on it sends the button");
        assert!(s.letter('m'));
        assert_eq!(std::mem::take(&mut s.events), vec![json!({"kind": "button", "key": "msnfolder"})]);
        assert!(s.outcome.is_none());
        s.back();
        assert_eq!(s.outcome, Some(Outcome::Ok("close")), "B goes back to the map");
        let lw = State::new(ScreenData::parse("flight", &sample("flight_lw").unwrap()).unwrap());
        assert_eq!(labels(&lw), vec!["Hostiles List", "Close"]);
        assert!(format!("{:?}", lw.form).contains("You fly RAF flights only."), "why not is a row");
        let mut bad = sample("flight").unwrap();
        bad["buttons"] = json!([{"key": "flyit"}]);
        assert!(ScreenData::parse("flight", &bad).is_err(), "the take-over's Fly is not a flight panel button");
    }

    #[test]
    fn takeover_buttons_go_out_as_button_events_and_close_declines() {
        let mut s = st("takeover");
        assert_eq!(s.heading(), "Combat Flight Sim 1940: Take over?");
        assert_eq!(labels(&s), vec!["Pause", "Play", "Fly", "Close"]);
        for (c, k) in [('p', "pause"), ('l', "play"), ('f', "flyit")] {
            assert!(s.letter(c), "{c}");
            assert_eq!(std::mem::take(&mut s.events), vec![json!({"kind": "button", "key": k})]);
        }
        assert!(s.outcome.is_none());
        let mut bad = sample("takeover").unwrap();
        bad["buttons"] = json!([{"key": "centre"}]);
        assert!(ScreenData::parse("takeover", &bad).is_err());
    }

}
