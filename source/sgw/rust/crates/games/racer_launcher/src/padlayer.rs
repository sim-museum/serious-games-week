// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use std::cell::RefCell;
use std::collections::{BTreeMap, VecDeque};
use std::rc::Rc;
use std::time::Instant;

use iq_common::palette::{mnemonic_parts, MenuNode};
use iq_common::zoom::Screen as PadGeometry;
use iq_pad::buttons::DEFAULT;
use iq_pad::dev::{Button, PadEvent, PadSource, SharedPads};
use iq_pad::focus::{nearest, Point};
use iq_pad::menu;
use iq_pad::screen::{Dialog, DialogAct, Dispatcher, Global, PadScreen};
use iq_pad::Rect;
use slint::ComponentHandle;

use crate::dashview::{Hot, DH, DW};
use crate::ui::{DashWindow, Launcher, PadState, State};

pub const PAGES: [(&str, &str); 9] = [
    ("drive", "Drive"), ("garage", "Garage"), ("replays", "Replays"), ("analyse", "Analyse"), ("dash", "Telemetry"),
    ("engine", "Engine"), ("calibrate", "Calibrate"), ("settings", "Settings"), ("about", "About"),
];

pub const GAME_LINES: &str = "Sim Racing launcher (pad or joystick)\n\
D-pad  move over the controls (left / right change a list or a number)      A  use      B  back to Drive      Y  next screen\n\
Start  menu (screens, text size, full screen, leave)      Back  this card\n\
Alt + a screen's underlined letter  go to that screen, then a letter  use that control (Esc closes the letters)\n\
Ctrl + / - / 0  text size      F11  full screen or a window";

pub const WINDOW_LINES: &str = "Sim Racing telemetry window\nD-pad  move over the panels      A  use      X  recording mode      LT  average      RT  next trainer point\nLB  left panel      RB  technical panel      Y  dash page      Start  menu      Back  this card";

const RING_SEAT: u32 = 0x2e9d48;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Button,
    Combo,
    Spin,
    Check,
    Text,
}

impl Kind {
    fn of(code: i32) -> Kind {
        match code {
            1 => Kind::Combo,
            2 => Kind::Spin,
            3 => Kind::Check,
            4 => Kind::Text,
            _ => Kind::Button,
        }
    }
}

#[derive(Clone, Debug)]
pub struct SpotRec {
    pub label: String,
    pub kind: Kind,
    pub rect: Rect,
    pub epoch: i64,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Out {
    Act { id: String, dir: i32 },
    Page(String),
    Text(i32),
    FullScreen(bool),
    Quit,
    DashKey(&'static str),
    DashClick { x: f64, y: f64, win: bool },
    DialogPress(String),
    DialogAct(DialogAct),
    Click { id: String, win: bool },
}

pub struct Ctx {
    pub win: bool,
    pub spots: BTreeMap<String, SpotRec>,
    pub epoch: i64,
    pub valid: i64,
    pub page: String,
    pub size: (i32, i32),
    pub top: i32,
    pub bottom: i32,
    pub guest: bool,
    pub card_open: bool,
    pub menu: Option<usize>,
    pub armed: bool,
    pub note: String,
    pub out: Vec<Out>,
    pub focus: Option<String>,
    pub reveal: Option<String>,
    pub canvas: (f64, f64),
    pub hot: Vec<(crate::scene::Rect, Hot)>,
    pub dialog: Option<Dialog>,
    pub scan: Vec<Point>,
    pub dialog_scan: Option<Vec<Point>>,
    pub pad_on: bool,
    pub follow: iq_pad::hints::Follow,
}

pub const CARD_CLOSE: &str = "card:close";

pub fn reading(points: &[Point]) -> Vec<usize> {
    let mut by_y: Vec<usize> = (0..points.len()).collect();
    by_y.sort_by_key(|&i| points[i].rect.center().1);
    let mut rows: Vec<Vec<usize>> = vec![];
    let mut anchor = (0, 0);
    for i in by_y {
        let (_, cy) = points[i].rect.center();
        if rows.is_empty() || cy - anchor.0 > anchor.1.max(points[i].rect.h) / 2 {
            anchor = (cy, points[i].rect.h);
            rows.push(vec![]);
        }
        rows.last_mut().unwrap().push(i);
    }
    rows.into_iter().flat_map(|mut r| { r.sort_by_key(|&i| points[i].rect.center().0); r }).collect()
}

fn hot_label(h: &Hot) -> String {
    match h {
        Hot::NextLeft => "Left panel".into(),
        Hot::NextPage => "Dash page".into(),
        Hot::NextTech => "Technical panel".into(),
        Hot::ToggleAvg => "Average / current".into(),
        Hot::Go(k) => format!("Trainer start point {k}"),
    }
}

impl Ctx {
    pub fn new(win: bool, guest: bool) -> Ctx {
        Ctx {
            win, spots: BTreeMap::new(), epoch: 0, valid: 0, page: "drive".into(), size: (1100, 760), top: 40, bottom: 26, guest,
            card_open: false, menu: None, armed: false, note: String::new(), out: vec![], focus: None, reveal: None, canvas: (0.0, 0.0), hot: vec![], dialog: None,
            scan: vec![], dialog_scan: None, pad_on: false, follow: iq_pad::hints::Follow::last_used(iq_pad::InputKind::KeyboardMouse),
        }
    }

    pub fn report(&mut self, id: &str, label: &str, kind: i32, x: f32, y: f32, w: f32, h: f32) {
        let rect = Rect::new(x.round() as i32, y.round() as i32, w.round() as i32, h.round() as i32);
        self.spots.insert(id.to_string(), SpotRec { label: label.to_string(), kind: Kind::of(kind), rect, epoch: self.epoch });
    }

    fn is_pinned(id: &str) -> bool {
        id == "drive:start" || id == "drive:stop"
    }

    fn is_bar(id: &str) -> bool {
        id.starts_with("tab:") || id.starts_with("launcher:")
    }

    pub fn all_points(&self) -> Vec<Point> {
        if self.win {
            return self.hot_points();
        }
        let mut v: Vec<Point> = vec![];
        if self.page != "about" {
            for (id, s) in &self.spots {
                if s.epoch >= self.valid && s.rect.w > 0 && s.rect.h > 0 {
                    v.push(Point::new(id, s.rect, &s.label));
                }
            }
            if self.page == "dash" {
                v.extend(self.hot_points());
            }
        }
        v
    }

    fn hot_points(&self) -> Vec<Point> {
        let (cw, ch) = self.canvas;
        if cw < 4.0 || ch < 4.0 {
            return vec![];
        }
        let (sx, sy) = (cw / DW, ch / DH);
        let oy = if self.win { 0.0 } else { self.top as f64 };
        self.hot
            .iter()
            .enumerate()
            .filter(|(_, (r, _))| r[2] > 0.0 && r[3] > 0.0)
            .map(|(i, (r, h))| Point::new(&format!("hot:{i}"), Rect::new((r[0] * sx) as i32, (oy + r[1] * sy) as i32, (r[2] * sx).max(2.0) as i32, (r[3] * sy).max(2.0) as i32), &hot_label(h)))
            .collect()
    }

    fn view(&self) -> Rect {
        Rect::new(0, self.top, self.size.0, (self.size.1 - self.top - self.bottom).max(1))
    }

    pub fn visible_points(&self) -> Vec<Point> {
        let v = self.view();
        self.all_points()
            .into_iter()
            .filter(|p| {
                if Self::is_bar(&p.id) || Self::is_pinned(&p.id) || self.win {
                    return true;
                }
                let (cx, cy) = p.rect.center();
                v.contains(cx, cy)
            })
            .collect()
    }

    pub fn use_point(&mut self, id: &str) {
        self.armed = false;
        if id == CARD_CLOSE {
            self.card_open = false;
            return;
        }
        if let Some(i) = id.strip_prefix("hot:").and_then(|n| n.parse::<usize>().ok()) {
            if let Some(p) = self.all_points().into_iter().find(|p| p.id == id) {
                let (cx, cy) = p.rect.center();
                let oy = if self.win { 0 } else { self.top };
                let _ = i;
                self.out.push(Out::DashClick { x: cx as f64, y: (cy - oy) as f64, win: self.win });
            }
            return;
        }
        self.out.push(Out::Act { id: id.to_string(), dir: 1 });
    }

    pub fn grid_points_now(&self) -> Vec<Point> {
        if self.card_open {
            return vec![Point::new(CARD_CLOSE, Rect::new(0, 0, self.size.0, self.size.1), "Close the card")];
        }
        if self.menu.is_some() {
            return self.scan.clone();
        }
        let all = self.all_points();
        let vis: std::collections::BTreeSet<String> = self.visible_points().into_iter().map(|p| p.id).collect();
        let own: std::collections::BTreeSet<String> = all.iter().map(|p| p.id.clone()).collect();
        iq_ui::pointscan::merge(all, self.scan.clone()).into_iter().filter(|p| !own.contains(&p.id) || vis.contains(&p.id)).collect()
    }

    fn focus_kind(&self) -> Option<(String, Kind)> {
        let id = self.focus.clone()?;
        let s = self.spots.get(&id)?;
        Some((id, s.kind))
    }

    pub fn menu_rows(&self) -> Vec<(String, Out)> {
        let mut v: Vec<(String, Out)> = vec![];
        if !self.guest && !self.win {
            for (name, title) in PAGES {
                v.push((format!("Show {title}"), Out::Page(name.into())));
            }
        }
        v.push(("Help".into(), Out::DashKey("card")));
        v.push(("Larger text".into(), Out::Text(1)));
        v.push(("Smaller text".into(), Out::Text(-1)));
        v.push(("Normal text size".into(), Out::Text(0)));
        v.push(("Full screen (F11)".into(), Out::FullScreen(self.win)));
        v.push((if self.guest { "Leave" } else if self.win { "Close this menu" } else { "Quit the launcher" }.into(), if self.win && !self.guest { Out::DashKey("close") } else { Out::Quit }));
        v
    }

    pub fn menu_title(&self) -> &'static str {
        if self.guest { "Your seat" } else { "Menu" }
    }

    fn run_menu_row(&mut self, i: usize) {
        let rows = self.menu_rows();
        self.menu = None;
        let Some((_, o)) = rows.into_iter().nth(i) else { return };
        match o {
            Out::DashKey("card") => self.card_open = true,
            Out::DashKey("close") => {}
            Out::Page(p) => {
                self.page = p.clone();
                self.armed = false;
                self.out.push(Out::Page(p));
            }
            o => self.out.push(o),
        }
    }

    pub fn menu_click(&mut self, i: i32) {
        if i < 0 {
            self.menu = None;
        } else {
            self.run_menu_row(i as usize);
        }
    }

    fn menu_press(&mut self, i: usize, b: Button, repeat: bool) -> bool {
        let n = self.menu_rows().len();
        match b {
            Button::Up => self.menu = Some(i.saturating_sub(1)),
            Button::Down => self.menu = Some((i + 1).min(n - 1)),
            Button::A | Button::Start if !repeat => self.run_menu_row(i),
            Button::B if !repeat => self.menu = None,
            _ => return true,
        }
        true
    }

    pub fn bar(&self) -> Vec<MenuNode> {
        let mut bar: Vec<MenuNode> = PAGES.iter().map(|(_, t)| MenuNode::menu(t, vec![])).collect();
        menu::assign_bar(&mut bar);
        bar
    }

    pub fn tab_texts(&self) -> Vec<String> {
        self.bar()
            .iter()
            .map(|n| {
                let (pre, mn, post) = mnemonic_parts(&n.text);
                if mn.is_empty() { pre + &post } else { format!("{pre}{mn}\u{332}{post}") }
            })
            .collect()
    }

    pub fn item_letters(&self) -> Vec<(char, String, String)> {
        let mut pts: Vec<Point> = self.all_points().into_iter().filter(|p| !p.id.starts_with("tab:") && !p.id.starts_with("hot:")).collect();
        let order = reading(&pts);
        pts = order.into_iter().map(|i| pts[i].clone()).collect();
        let is_button = |p: &Point| self.spots.get(&p.id).is_some_and(|s| s.kind == Kind::Button);
        let mut prio: Vec<usize> = (0..pts.len()).filter(|&i| is_button(&pts[i])).collect();
        prio.extend((0..pts.len()).filter(|&i| !is_button(&pts[i])));
        let mut items: Vec<MenuNode> = prio.iter().map(|&i| MenuNode::item(i, &pts[i].label.replace('&', "&&"), "")).collect();
        menu::assign(&mut items);
        let mut v: Vec<(usize, char)> = items
            .iter()
            .filter_map(|n| {
                let (_, mn, _) = mnemonic_parts(&n.text);
                Some((n.id, mn.chars().next()?.to_lowercase().next()?))
            })
            .collect();
        v.sort_by_key(|x| x.0);
        v.into_iter().map(|(i, c)| (c, pts[i].id.clone(), pts[i].label.clone())).collect()
    }

    pub fn key(&mut self, text: &str, alt: bool) -> bool {
        if self.win {
            return false;
        }
        if self.card_open {
            self.card_open = false;
            return true;
        }
        let mut it = text.chars();
        let (Some(ch), None) = (it.next(), it.next()) else { return false };
        if ch == '\u{1b}' {
            let was = self.armed || self.menu.is_some();
            self.armed = false;
            self.menu = None;
            return was;
        }
        if !ch.is_alphanumeric() {
            return false;
        }
        let l = ch.to_lowercase().next().unwrap_or(ch);
        if alt {
            let bar = self.bar();
            if let Some(i) = menu::menu_of_letter(&bar, &l.to_string()) {
                let p = PAGES[i].0.to_string();
                self.page = p.clone();
                self.armed = true;
                self.out.push(Out::Page(p));
                return true;
            }
        }
        if alt || self.armed {
            if let Some((_, id, _)) = self.item_letters().into_iter().find(|(c, _, _)| *c == l) {
                self.out.push(Out::Act { id, dir: 1 });
                return true;
            }
        }
        false
    }

    pub fn hint(&self) -> String {
        if self.armed {
            let items: Vec<String> = self.item_letters().iter().map(|(c, _, l)| format!("[{c}] {l}")).collect();
            let title = PAGES.iter().find(|p| p.0 == self.page).map_or("", |p| p.1);
            return format!("{title}: {}   (Esc closes)", items.join("  "));
        }
        if !self.note.is_empty() {
            return self.note.clone();
        }
        if self.follow.kind() == iq_pad::InputKind::KeyboardMouse {
            return if self.win {
                "Keys: Tab  next control   Space  press it   F1  help   Ctrl + / -  text size   F11  full screen".into()
            } else {
                "Keys: Tab  next control   Space  press it   Up / Down  change a list   Alt + a screen's letter  that screen   F1  help   Ctrl + / -  text size".into()
            };
        }
        let keys = if self.win {
            "Pad: D-pad choose   A use   X recording mode   LT average   RT next point   Start menu   Back help"
        } else {
            "Pad: D-pad choose / change   A use   B Drive   Y next screen   Start menu   Back help"
        };
        if self.pad_on { format!("{keys}   {}", iq_pad::grid::HINT_OPEN) } else { keys.to_string() }
    }

    fn dash_action(&mut self, b: Button, repeat: bool) -> bool {
        if repeat {
            return false;
        }
        let key = match b {
            Button::X => "mode",
            Button::Lt => "avg",
            Button::Rt => "next",
            Button::Lb if self.win => "left",
            Button::Rb if self.win => "tech",
            Button::Y if self.win => "page",
            _ => return false,
        };
        if self.win || self.page == "dash" {
            self.out.push(Out::DashKey(key));
            return true;
        }
        false
    }
}

impl PadScreen for Ctx {
    fn dialog(&self) -> Option<Dialog> {
        self.dialog.clone()
    }

    fn dialog_activate(&mut self, _seat: i64, id: &str) {
        self.out.push(Out::DialogPress(id.to_string()));
    }

    fn dialog_act(&mut self, _seat: i64, act: DialogAct) {
        self.out.push(Out::DialogAct(act));
    }

    fn modal(&self) -> bool {
        self.card_open || self.menu.is_some()
    }

    fn screen(&self) -> PadGeometry {
        PadGeometry::new(self.size.0, self.size.1)
    }

    fn points(&self) -> Vec<Point> {
        self.visible_points()
    }

    fn grid_points(&self) -> Vec<Point> {
        self.grid_points_now()
    }

    fn dialog_grid_points(&self, d: &Dialog) -> Vec<Point> {
        self.dialog_scan.clone().unwrap_or_else(|| d.points.clone())
    }

    fn grid_click(&mut self, id: &str) -> bool {
        if iq_ui::pointscan::centre_of(id).is_none() {
            return false;
        }
        self.armed = false;
        self.out.push(Out::Click { id: id.to_string(), win: self.win });
        true
    }

    fn activate(&mut self, _seat: i64, point: &str) {
        self.use_point(point);
    }

    fn action(&mut self, _seat: i64, b: Button, repeat: bool) -> bool {
        if self.card_open {
            if !repeat {
                self.card_open = false;
            }
            return true;
        }
        if let Some(i) = self.menu {
            return self.menu_press(i, b, repeat);
        }
        self.armed = false;
        if !self.win && b == Button::B && !repeat {
            if self.page != "drive" {
                self.page = "drive".into();
                self.out.push(Out::Page("drive".into()));
                return true;
            }
            return false;
        }
        if let Some((id, k)) = self.focus_kind() {
            if matches!(k, Kind::Combo | Kind::Spin) && matches!(b, Button::Left | Button::Right) {
                self.out.push(Out::Act { id, dir: if b == Button::Left { -1 } else { 1 } });
                return true;
            }
        }
        if self.dash_action(b, repeat) {
            return true;
        }
        if matches!(b, Button::Lb | Button::Rb) && !repeat {
            let pts = self.visible_points();
            let order = reading(&pts);
            if !order.is_empty() {
                let at = self.focus.as_ref().and_then(|f| order.iter().position(|&i| pts[i].id == *f));
                let n = order.len() as i64;
                let k = match at {
                    Some(k) => (k as i64 + if b == Button::Rb { 1 } else { -1 }).rem_euclid(n),
                    None => if b == Button::Rb { 0 } else { n - 1 },
                } as usize;
                self.reveal = Some(pts[order[k]].id.clone());
            }
            return true;
        }
        if let (Some((dx, dy)), Some(id)) = (b.dir(), self.focus.clone()) {
            if dy != 0 && !self.win {
                let vis = self.visible_points();
                let all = self.all_points();
                if let (Some(vi), Some(ai)) = (vis.iter().position(|p| p.id == id), all.iter().position(|p| p.id == id)) {
                    if nearest(&vis, vi, (dx, dy)).is_none() {
                        if let Some(j) = nearest(&all, ai, (dx, dy)) {
                            self.reveal = Some(all[j].id.clone());
                            return true;
                        }
                    }
                }
            }
        }
        false
    }

    fn screens(&self) -> usize {
        if self.win { 1 } else { PAGES.len() }
    }

    fn current_screen(&self) -> usize {
        PAGES.iter().position(|p| p.0 == self.page).unwrap_or(0)
    }

    fn set_screen(&mut self, i: usize) {
        if let Some((p, _)) = PAGES.get(i) {
            self.page = p.to_string();
            self.armed = false;
            self.out.push(Out::Page(p.to_string()));
        }
    }

    fn global(&mut self, _seat: i64, g: Global) {
        match g {
            Global::Card => self.card_open = !self.card_open,
            Global::Menu { guest } => {
                self.guest = guest;
                self.menu = Some(0);
            }
            Global::Who => self.note = if self.guest { "You are a guest at this game.".into() } else { "You are the host: this launcher is yours.".into() },
        }
    }
}

pub struct PadLayer {
    pub d: Dispatcher,
    pub c: Ctx,
    pub wd: Dispatcher,
    pub wc: Ctx,
    pub pads: SharedPads,
    pub source: Box<dyn PadSource>,
    pub queue: VecDeque<(String, bool)>,
    pub quit: bool,
    pub launcher: Option<slint::Weak<Launcher>>,
    pub clicks: Vec<(bool, String)>,
    pub last_click: Option<String>,
}

impl PadLayer {
    pub fn new(guest: bool) -> PadLayer {
        let pads = SharedPads::new();
        let mk = |label: &str| Dispatcher::new_pointing(0, !guest, RING_SEAT, label, DEFAULT);
        PadLayer { d: mk("You"), c: Ctx::new(false, guest), wd: mk("You"), wc: Ctx::new(true, guest), source: Box::new(pads.clone()), pads, queue: VecDeque::new(), quit: false, launcher: None, clicks: vec![], last_click: None }
    }

    pub fn set_guest(&mut self, guest: bool) {
        self.c.guest = guest;
        self.wc.guest = guest;
        self.d.host = !guest;
        self.wd.host = !guest;
    }

    pub fn push(&mut self, names: &[&str]) {
        if !names.is_empty() {
            let now = Instant::now();
            self.c.follow.used(iq_pad::InputKind::Pad, now);
            self.wc.follow.used(iq_pad::InputKind::Pad, now);
        }
        self.queue.extend(names.iter().map(|n| (n.to_string(), false)));
    }
}

fn window_state(win: &Launcher, c: &mut Ctx) {
    let sf = win.window().scale_factor().max(0.1);
    let sz = win.window().size();
    c.size = ((sz.width as f32 / sf).round() as i32, (sz.height as f32 / sf).round() as i32);
    c.top = win.get_top_bar_height().round() as i32;
    c.bottom = (win.get_bottom_bar_height() + win.get_action_bar_height()).round() as i32;
    c.page = win.get_page().to_string();
}

pub fn apply(s: &mut State, win: &Launcher, outs: Vec<Out>) {
    let g = win.global::<PadState>();
    for o in outs {
        match o {
            Out::Act { id, dir } => {
                g.set_cmd_id(id.into());
                g.set_cmd_dir(dir);
                g.set_cmd_serial(g.get_cmd_serial() + 1);
            }
            Out::DialogPress(id) => {
                iq_ui::dialogpad::activate_under(win, "AboutDialog", &id);
            }
            Out::DialogAct(DialogAct::Back) => {
                if !iq_ui::dialogpad::back_under(win, "AboutDialog") {
                    win.set_page("drive".into());
                }
            }
            Out::DialogAct(DialogAct::Scroll(p)) => {
                iq_ui::dialogpad::scroll_under(win, "AboutDialog", p);
            }
            Out::Page(p) => {
                g.set_scroll_y(0.0);
                win.set_page(p.into());
            }
            Out::Text(d) => {
                s.text_step(d);
                s.sync(win);
            }
            Out::FullScreen(dash) => {
                s.toggle_full_screen(dash);
                s.sync(win);
            }
            Out::Quit => s.pad.quit = true,
            Out::Click { id, win } => {
                s.pad.last_click = Some(id.clone());
                s.pad.clicks.push((win, id));
            }
            Out::DashKey(k) => {
                if crate::dash_ui::key(&mut s.dash, k) {
                    crate::dash_ui::push(&mut s.dash, win);
                }
            }
            Out::DashClick { x, y, win: w } => {
                s.pad.last_click = Some(format!("hot@{x:.0},{y:.0}"));
                if crate::dash_ui::click(&mut s.dash, x, y, w) {
                    crate::dash_ui::push(&mut s.dash, win);
                }
            }
        }
    }
}

fn scroll_to(win: &Launcher, c: &Ctx, id: &str) {
    let Some(s) = c.spots.get(id).filter(|s| !Ctx::is_bar(id) && !Ctx::is_pinned(id) && s.epoch >= c.valid) else { return };
    let v = c.view();
    let g = win.global::<PadState>();
    let cur = g.get_scroll_y();
    let margin = 8;
    let mut new = cur;
    if s.rect.y < v.y {
        new = cur + (v.y - s.rect.y + margin) as f32;
    } else if s.rect.y + s.rect.h > v.y + v.h {
        new = cur - (s.rect.y + s.rect.h - (v.y + v.h) + margin) as f32;
    }
    if new != cur {
        g.set_scroll_y(new.min(0.0));
    }
}

fn run_presses(d: &mut Dispatcher, c: &mut Ctx, queue: &mut VecDeque<(String, bool)>, now: Instant) -> bool {
    let mut changed = false;
    while let Some((name, repeat)) = queue.pop_front() {
        c.focus = d.focus.id.clone();
        changed |= d.press(c, &PadEvent { pad: String::new(), name, repeat }, now);
        if let Some(id) = c.reveal.take() {
            d.focus.id = Some(id);
        }
        if !c.out.is_empty() {
            break;
        }
    }
    c.focus = d.focus.id.clone();
    changed |= d.tick(c, now);
    changed
}

pub fn pads_muted(s: &State) -> bool {
    s.child.is_some() || !s.seat_children.is_empty() || s.calib.as_ref().is_some_and(|c| c.reading())
        || s.controls.as_ref().is_some_and(|c| c.listening())
}

pub fn tick(st: &Rc<RefCell<State>>, win: &Launcher) {
    let Ok(mut guard) = st.try_borrow_mut() else { return };
    let s = &mut *guard;
    let now = Instant::now();
    s.pad.c.valid = s.pad.c.epoch;
    s.pad.c.epoch += 1;
    let valid = s.pad.c.valid;
    s.pad.c.spots.retain(|_, r| r.epoch + 3 >= valid);
    let focus_before = s.pad.d.focus.id.clone();
    win.global::<PadState>().set_epoch(s.pad.c.epoch as i32);
    window_state(win, &mut s.pad.c);
    s.pad.c.dialog = open_dialog(win);
    s.pad.c.hot = s.dash.hot.clone();
    s.pad.c.canvas = s.dash.wh;
    let polled = s.pad.source.poll(now);
    let pad_on = !polled.is_empty() || !s.pad.source.pads().is_empty();
    s.pad.c.pad_on = pad_on;
    s.pad.wc.pad_on = pad_on;
    if let Some(e) = polled.iter().rev().find(|e| !e.pad.is_empty()) {
        let joy = e.pad.starts_with("evdev:");
        s.pad.d.joystick = joy;
        s.pad.wd.joystick = joy;
    }
    if let Some(e) = polled.last() {
        let kind = if e.pad.starts_with("evdev:") { iq_pad::InputKind::Wheel } else { iq_pad::InputKind::Pad };
        s.pad.c.follow.used(kind, now);
        s.pad.wc.follow.used(kind, now);
    }
    s.pad.c.follow.tick(now);
    s.pad.wc.follow.tick(now);
    let mut new: Vec<(String, bool)> = polled.into_iter().map(|e| (e.name, e.repeat)).collect();
    if pads_muted(s) {
        new.clear();
    }
    let win_open = s.dash.window.is_some();
    let target_win = win_open && s.dash.window.as_ref().is_some_and(|w| w.window().is_visible());
    if target_win {
        if let Some(w) = s.dash.window.as_ref().map(|w| w.clone_strong()) {
            s.pad.wc.hot = s.dash.whot.clone();
            s.pad.wc.canvas = s.dash.wwh;
            let sf = w.window().scale_factor().max(0.1);
            let sz = w.window().size();
            s.pad.wc.size = ((sz.width as f32 / sf).round() as i32, (sz.height as f32 / sf).round() as i32);
            s.pad.queue.extend(new);
            if s.help_win.help.open {
                for (name, repeat) in std::mem::take(&mut s.pad.queue) {
                    crate::help::window_pad_press(s, &name, repeat);
                }
            }
            if s.pad.wd.grid_open() || !s.pad.queue.is_empty() {
                s.pad.wc.scan = iq_ui::pointscan::scan(&w, None);
            }
            let PadLayer { wd, wc, queue, .. } = &mut s.pad;
            run_presses(wd, wc, queue, now);
            let outs = std::mem::take(&mut s.pad.wc.out);
            apply(s, win, outs);
            if s.pad.wd.grid_open() {
                s.pad.wc.scan = iq_ui::pointscan::scan(&w, None);
            }
            draw_window(s, &w);
        }
    } else {
        s.pad.queue.extend(new);
        if s.help.help.open {
            for (name, repeat) in std::mem::take(&mut s.pad.queue) {
                crate::help::launcher_pad_press(s, &name, repeat);
            }
        }
        if s.pad.d.grid_open() || !s.pad.queue.is_empty() {
            scan_window(win, &mut s.pad.c);
        }
        let PadLayer { d, c, queue, .. } = &mut s.pad;
        run_presses(d, c, queue, now);
        let outs = std::mem::take(&mut s.pad.c.out);
        apply(s, win, outs);
    }
    if s.pad.d.grid_open() {
        scan_window(win, &mut s.pad.c);
    }
    if s.pad.d.focus.id != focus_before {
        if let Some(id) = s.pad.d.focus.id.clone() {
            scroll_to(win, &s.pad.c, &id);
        }
    }
    draw(s, win);
    if s.pad.quit {
        let _ = slint::quit_event_loop();
    }
    let clicks = std::mem::take(&mut s.pad.clicks);
    let dash = s.dash.window.as_ref().map(|w| w.clone_strong());
    drop(guard);
    for (in_dash, id) in clicks {
        match (&dash, in_dash) {
            (Some(d), true) => iq_ui::pointscan::click_id(d.window(), &id),
            _ => iq_ui::pointscan::click_id(win.window(), &id),
        };
    }
}

pub fn scan_window(win: &Launcher, c: &mut Ctx) {
    c.scan = iq_ui::pointscan::scan(win, if c.menu.is_some() { Some("StartMenuPanel") } else { None });
    c.dialog_scan = c.dialog.as_ref().map(|_| iq_ui::pointscan::scan(win, Some("AboutDialog")));
}

fn open_dialog(win: &Launcher) -> Option<Dialog> {
    if win.get_page() == "about" { iq_ui::dialogpad::dialog_under(win, "about", "AboutDialog") } else { None }
}

fn menu_texts(c: &Ctx) -> Vec<slint::SharedString> {
    c.menu_rows().into_iter().map(|(t, _)| t.into()).collect()
}

pub fn draw(s: &mut State, win: &Launcher) {
    crate::help::sync(s, win);
    let rings = iq_ui::pad::ring_views(&if s.pad.c.dialog.is_some() { s.pad.d.dialog_rings(&s.pad.c) } else { s.pad.d.rings(&s.pad.c) });
    let g = win.global::<PadState>();
    let rows: Vec<crate::ui::PadRing> = rings.iter().map(|r| crate::ui::PadRing { x: r.x, y: r.y, w: r.w, h: r.h, colour: r.colour, label: r.label.clone(), kind: r.kind }).collect();
    g.set_rings(slint::ModelRc::new(slint::VecModel::from(rows)));
    let c = &s.pad.c;
    g.set_card_open(c.card_open);
    g.set_card_text(iq_ui::padnav::card_grid(GAME_LINES).into());
    g.set_menu_open(c.menu.is_some());
    g.set_menu_title(c.menu_title().into());
    g.set_menu_items(slint::ModelRc::new(slint::VecModel::from(menu_texts(c))));
    g.set_menu_index(c.menu.map_or(0, |i| i as i32));
    let hint = if !s.pad.d.note.is_empty() {
        s.pad.d.note.clone()
    } else if s.pad.d.grid_open() {
        s.pad.d.hint(c)
    } else {
        c.hint()
    };
    g.set_hint(hint.into());
    g.set_pad_in_use(c.follow.kind() != iq_pad::InputKind::KeyboardMouse);
    g.set_tabs(slint::ModelRc::new(slint::VecModel::from(c.tab_texts().into_iter().map(slint::SharedString::from).collect::<Vec<_>>())));
}

pub fn draw_window(s: &mut State, w: &DashWindow) {
    crate::help::sync_window(s, w);
    let rings = iq_ui::pad::ring_views(&s.pad.wd.rings(&s.pad.wc));
    let g = w.global::<PadState>();
    let rows: Vec<crate::ui::PadRing> = rings.iter().map(|r| crate::ui::PadRing { x: r.x, y: r.y, w: r.w, h: r.h, colour: r.colour, label: r.label.clone(), kind: r.kind }).collect();
    g.set_rings(slint::ModelRc::new(slint::VecModel::from(rows)));
    let c = &s.pad.wc;
    g.set_card_open(c.card_open);
    g.set_card_text(iq_ui::padnav::card_grid(WINDOW_LINES).into());
    g.set_menu_open(c.menu.is_some());
    g.set_menu_title(c.menu_title().into());
    g.set_menu_items(slint::ModelRc::new(slint::VecModel::from(menu_texts(c))));
    g.set_menu_index(c.menu.map_or(0, |i| i as i32));
}

pub fn wire(st: &Rc<RefCell<State>>, win: &Launcher) -> slint::Timer {
    let g = win.global::<PadState>();
    let st2 = st.clone();
    g.on_spot(move |id, label, kind, x, y, w, h| {
        if let Ok(mut s) = st2.try_borrow_mut() {
            s.pad.c.report(&id, &label, kind, x, y, w, h);
        }
    });
    let (st2, wk) = (st.clone(), win.as_weak());
    win.on_pad_key(move |text, alt| {
        let Some(w) = wk.upgrade() else { return false };
        let Ok(mut s) = st2.try_borrow_mut() else { return false };
        let s = &mut *s;
        window_state(&w, &mut s.pad.c);
        s.pad.c.follow.used(iq_pad::InputKind::KeyboardMouse, std::time::Instant::now());
        s.pad.wc.follow.used(iq_pad::InputKind::KeyboardMouse, std::time::Instant::now());
        let used = s.pad.c.key(&text, alt);
        let outs = std::mem::take(&mut s.pad.c.out);
        apply(s, &w, outs);
        draw(s, &w);
        used
    });
    let (st2, wk) = (st.clone(), win.as_weak());
    g.on_menu_clicked(move |i| {
        let Some(w) = wk.upgrade() else { return };
        let Ok(mut s) = st2.try_borrow_mut() else { return };
        let s = &mut *s;
        s.pad.c.menu_click(i);
        let outs = std::mem::take(&mut s.pad.c.out);
        apply(s, &w, outs);
        draw(s, &w);
    });
    let (st2, wk) = (st.clone(), win.as_weak());
    g.on_card_close(move || {
        let Some(w) = wk.upgrade() else { return };
        let Ok(mut s) = st2.try_borrow_mut() else { return };
        s.pad.c.card_open = false;
        draw(&mut s, &w);
    });
    {
        let mut s = st.borrow_mut();
        s.pad.launcher = Some(win.as_weak());
        let tabs = s.pad.c.tab_texts();
        win.global::<PadState>().set_tabs(slint::ModelRc::new(slint::VecModel::from(tabs.into_iter().map(slint::SharedString::from).collect::<Vec<_>>())));
    }
    let timer = slint::Timer::default();
    let (st2, wk) = (st.clone(), win.as_weak());
    timer.start(slint::TimerMode::Repeated, std::time::Duration::from_millis(40), move || {
        if let Some(w) = wk.upgrade() {
            tick(&st2, &w);
        }
    });
    timer
}

pub fn wire_window(st: &Rc<RefCell<State>>, w: &DashWindow) {
    let win = st.borrow().pad.launcher.clone().unwrap_or_default();
    let g = w.global::<PadState>();
    let (st2, wk) = (st.clone(), w.as_weak());
    g.on_menu_clicked(move |i| {
        let (Some(dw), Some(l)) = (wk.upgrade(), win.upgrade()) else { return };
        let Ok(mut s) = st2.try_borrow_mut() else { return };
        let s = &mut *s;
        s.pad.wc.menu_click(i);
        let outs = std::mem::take(&mut s.pad.wc.out);
        apply(s, &l, outs);
        draw_window(s, &dw);
    });
    let (st2, wk) = (st.clone(), w.as_weak());
    g.on_card_close(move || {
        let Some(dw) = wk.upgrade() else { return };
        let Ok(mut s) = st2.try_borrow_mut() else { return };
        s.pad.wc.card_open = false;
        draw_window(&mut s, &dw);
    });
}
