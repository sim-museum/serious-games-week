// SPDX-License-Identifier: MPL-2.0

use crate::bindings::jb;
use crate::input::MenuEv;
use crate::ui::canvas::{measure, Align, Canvas};
use crate::ui::menu::{self, geo, scrolled};
use crate::ui::{screens, Ctx, Ui};
use bevy::prelude::{Color, Vec2};
use iq_common::palette::{mnemonic_parts, MenuNode};
use iq_common::zoom::Screen;
use iq_pad::buttons::DEFAULT;
use iq_pad::dev::{Button, PadEvent};
use iq_pad::focus::Point;
use iq_pad::ring::{Ring, RingKind};
use iq_pad::screen::{Dispatcher, Global, PadScreen};
use iq_pad::Rect;
use std::time::Instant;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Head {
    Play,
    Game,
    Settings,
    Help,
    Seat,
}

fn nodes_of(l: &[(&str, &str)]) -> Vec<MenuNode> {
    l.iter().enumerate().map(|(i, (_, t))| MenuNode::item(i, &t.replace('&', "&&"), "")).collect()
}

pub fn bar(guest: bool) -> (Vec<MenuNode>, Vec<Head>) {
    let (mut v, heads) = if guest {
        (vec![MenuNode::menu("Seat", nodes_of(if crate::netplay::not_joiner() { menu::SEAT_LOCAL } else { menu::SEAT_JOINED }))], vec![Head::Seat])
    } else {
        let main = menu::MAIN;
        let play = &main[..3];
        let game: Vec<(&str, &str)> = main[3..].iter().copied().filter(|(id, _)| !["settings", "help"].contains(id)).collect();
        (
            vec![
                MenuNode::menu("Play", nodes_of(play)),
                MenuNode::menu("Game", nodes_of(&game)),
                MenuNode::menu("Settings", nodes_of(menu::SETTINGS)),
                MenuNode::menu("Help", nodes_of(menu::HELP)),
            ],
            vec![Head::Play, Head::Game, Head::Settings, Head::Help],
        )
    };
    iq_pad::menu::assign_bar(&mut v);
    (v, heads)
}

pub fn page_nodes(items: &[(String, String)]) -> Vec<MenuNode> {
    let mut v: Vec<MenuNode> = items
        .iter()
        .enumerate()
        .map(|(i, (id, l))| {
            let mut n = MenuNode::item(i, &l.replace('&', "&&"), "");
            n.separator = id == "noop";
            n
        })
        .collect();
    iq_pad::menu::assign(&mut v);
    v
}

pub fn letter_of(code: i64) -> Option<char> {
    (65..=90).contains(&code).then(|| ((code as u8) + 32) as char)
}

pub fn is_heading_letter(l: char) -> bool {
    let (b, _) = bar(!crate::netplay::not_joiner());
    iq_pad::menu::menu_of_letter(&b, &l.to_string()).is_some()
}

pub fn alt_heading(ui: &mut Ui, c: &mut Ctx, l: char) -> bool {
    let guest = ui.menu.guest || !crate::netplay::not_joiner();
    let (b, heads) = bar(guest);
    let Some(i) = iq_pad::menu::menu_of_letter(&b, &l.to_string()) else { return false };
    open_head(ui, c, heads[i], guest);
    true
}

fn page_of(head: Head) -> &'static str {
    match head {
        Head::Play | Head::Game | Head::Seat => "main",
        Head::Settings => "settings",
        Head::Help => "help",
    }
}

fn page_on_show(ui: &Ui) -> &'static str {
    match ui.menu.page.as_str() {
        "settings" | "bindings" | "scores" | "folder" => "settings",
        "help" | "log" => "help",
        "main" => "main",
        _ => "",
    }
}

pub fn alt_letter_in_menu(ui: &mut Ui, c: &mut Ctx, l: char) -> bool {
    let guest = ui.menu.guest || !crate::netplay::not_joiner();
    match alt_target(ui, l) {
        AltTarget::Head(h) => {
            open_head(ui, c, h, guest);
            true
        }
        AltTarget::Row(_) => run_letter(ui, c, l),
        AltTarget::Nothing => false,
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AltTarget {
    Head(Head),
    Row(usize),
    Nothing,
}

pub fn alt_target(ui: &Ui, l: char) -> AltTarget {
    let guest = ui.menu.guest || !crate::netplay::not_joiner();
    let (b, heads) = bar(guest);
    let head = iq_pad::menu::menu_of_letter(&b, &l.to_string()).map(|i| heads[i]);
    let row = iq_pad::menu::item_of_letter(&[MenuNode::menu("Page", page_nodes(&ui.menu.items))], 0, &l.to_string());
    match (head, row) {
        (Some(h), Some(i)) if page_of(h) == page_on_show(ui) => AltTarget::Row(i),
        (Some(h), _) => AltTarget::Head(h),
        (None, Some(i)) => AltTarget::Row(i),
        (None, None) => AltTarget::Nothing,
    }
}

pub fn open_head(ui: &mut Ui, c: &mut Ctx, head: Head, guest: bool) {
    ui.text_box = None;
    if !ui.menu.visible {
        ui.open_menu_as(c, guest);
    }
    match head {
        Head::Seat => {
            ui.menu.show_main();
        }
        Head::Play => {
            ui.menu.show_main();
            if !ui.menu.guest {
                let want = crate::settings::start_mode_or_default(&c.h.s.start_mode);
                ui.menu.selected = ui.menu.items.iter().position(|(id, _)| *id == want).unwrap_or(0);
            }
        }
        Head::Game => {
            ui.menu.show_main();
            ui.menu.selected = ui.menu.items.iter().position(|(id, _)| id == "multiplayer").unwrap_or(0);
        }
        Head::Settings => ui.menu.show_settings(0),
        Head::Help => ui.menu.show_help_page(),
    }
    menu::labels(ui, c);
}

pub fn run_letter(ui: &mut Ui, c: &mut Ctx, l: char) -> bool {
    let nodes = page_nodes(&ui.menu.items);
    let bar = vec![MenuNode::menu("Page", nodes)];
    let Some(i) = iq_pad::menu::item_of_letter(&bar, 0, &l.to_string()) else { return false };
    ui.menu.selected = i;
    let w = ui.menu.chosen();
    menu::choose_then_labels(ui, c, &w);
    true
}

#[allow(clippy::too_many_arguments)]
pub fn fit_mn(cv: &mut Canvas, x: f32, y: f32, s: &str, a: Align, w: f32, size: f32, col: Color, parts: Option<&(String, String, String)>) {
    cv.fit(x, y, s, a, w, size, col);
    let Some((pre, mn, _)) = parts else { return };
    if mn.is_empty() {
        return;
    }
    let mut sz = size;
    if w > 0.0 {
        let need = measure(s, size);
        if need > w {
            sz = (size * w / need).max(size * 0.6);
        }
    }
    let full = measure(s, sz);
    let start = match a {
        Align::Left => x,
        Align::Center => x + (w - full) * 0.5,
        Align::Right => x + w - full,
    };
    cv.rect(start + measure(pre, sz), y + 4.0, measure(mn, sz).max(4.0), 2.0, col);
}

pub fn row_parts(items: &[(String, String)]) -> Vec<Option<(String, String, String)>> {
    page_nodes(items).iter().map(|n| (!n.separator).then(|| mnemonic_parts(&n.text)).filter(|p| !p.1.is_empty())).collect()
}

pub fn bar_rects(ui: &Ui, o: (f32, f32)) -> Vec<(Head, f32, f32, f32, f32)> {
    let guest = ui.menu.guest || !crate::netplay::not_joiner();
    let (b, heads) = bar(guest);
    let mut x = o.0;
    let y = o.1 - 14.0;
    let mut v = vec![];
    for (n, h) in b.iter().zip(heads.iter()) {
        let parts = mnemonic_parts(&n.text);
        let text = format!("{}{}{}", parts.0, parts.1, parts.2);
        let wd = measure(&text, 18.0) + 28.0;
        v.push((*h, x, y - 24.0, wd, 32.0));
        x += wd + 8.0;
    }
    v
}

fn head_id(h: Head) -> &'static str {
    match h {
        Head::Play => "play",
        Head::Game => "game",
        Head::Settings => "settings",
        Head::Help => "help",
        Head::Seat => "seat",
    }
}

fn head_of_id(id: &str) -> Option<Head> {
    [Head::Play, Head::Game, Head::Settings, Head::Help, Head::Seat].into_iter().find(|h| head_id(*h) == id)
}

pub fn head_label(h: Head) -> &'static str {
    match h {
        Head::Play => "Play",
        Head::Game => "Game",
        Head::Settings => "Settings",
        Head::Help => "Help",
        Head::Seat => "Seat",
    }
}

pub fn draw_bar(ui: &Ui, cv: &mut Canvas, o: (f32, f32)) {
    let guest = ui.menu.guest || !crate::netplay::not_joiner();
    let (b, heads) = bar(guest);
    let open = match ui.menu.page.as_str() {
        "settings" | "bindings" | "scores" | "folder" => Some(Head::Settings),
        "help" | "log" => Some(Head::Help),
        "main" if guest => Some(Head::Seat),
        "main" => Some(Head::Play),
        _ => None,
    };
    let mut x = o.0;
    let y = o.1 - 14.0;
    for (n, h) in b.iter().zip(heads.iter()) {
        let parts = mnemonic_parts(&n.text);
        let text = format!("{}{}{}", parts.0, parts.1, parts.2);
        let wd = measure(&text, 18.0) + 28.0;
        let lit = open == Some(*h);
        cv.rect(x, y - 24.0, wd, 32.0, if lit { Color::srgba(0.3, 0.9, 0.4, 0.45) } else { Color::srgba(0.05, 0.12, 0.08, 0.85) });
        cv.frame(x, y - 24.0, wd, 32.0, Color::srgba(0.4, 1.0, 0.5, 0.8), 1.5);
        fit_mn(cv, x + 14.0, y - 2.0, &text, Align::Left, wd - 28.0, 18.0, Color::WHITE, Some(&parts));
        x += wd + 8.0;
    }
    cv.text(x + 8.0, y - 4.0, 300.0, "Alt + the underlined letter", 13.0, Color::srgb(0.75, 0.8, 0.75), Align::Left);
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    None,
    Menu,
    Dialog,
    Analysis,
    LastGame,
    Help,
}

pub fn kind(ui: &Ui, c: &Ctx) -> Kind {
    if ui.calib.is_some() || ui.lobby.open {
        return Kind::None;
    }
    if ui.last_game_open {
        return Kind::LastGame;
    }
    if ui.analysis.is_some() {
        return Kind::Analysis;
    }
    if ui.help_open {
        return Kind::Help;
    }
    if ui.pad_test.is_some() || ui.text_box.is_some() || ui.intro.is_some() || (ui.watch.is_some() && !ui.menu.visible) || ui.replay.playing {
        return Kind::None;
    }
    if ui.menu.visible && c.h.bind1.capturing.is_empty() {
        return Kind::Menu;
    }
    if ui.dialog_up && !ui.menu.visible {
        return Kind::Dialog;
    }
    Kind::None
}

struct SeatState {
    dev: i64,
    d: Dispatcher,
}

#[derive(Default)]
pub struct PadLayer {
    seats: Vec<SeatState>,
    pub shown: Option<i64>,
}

fn colour_of(seat: usize) -> u32 {
    let (r, g, b) = iq_sgwplay::lobby::SEAT_COLOURS[seat % iq_sgwplay::lobby::SEAT_COLOURS.len()];
    ((r as u32) << 16) | ((g as u32) << 8) | b as u32
}

impl PadLayer {
    fn take(&mut self, dev: i64, guest: bool) -> Dispatcher {
        let seat = if guest { 1 } else { 0 };
        let name = if guest { "Pad 2" } else { "Pad 1" };
        let mut d = match self.seats.iter().position(|s| s.dev == dev) {
            Some(i) => self.seats.remove(i).d,
            None => Dispatcher::new_pointing(seat, !guest, colour_of(seat as usize), name, DEFAULT),
        };
        d.host = !guest;
        d
    }
    fn put(&mut self, dev: i64, d: Dispatcher) {
        self.seats.push(SeatState { dev, d });
    }
    pub fn dispatcher(&self, dev: i64) -> Option<&Dispatcher> {
        self.seats.iter().find(|s| s.dev == dev).map(|s| &s.d)
    }
}

fn button_of(index: i64) -> Option<Button> {
    Some(match index {
        jb::A => Button::A,
        jb::B => Button::B,
        jb::X => Button::X,
        jb::Y => Button::Y,
        jb::BACK => Button::Back,
        jb::GUIDE => Button::Guide,
        jb::START => Button::Start,
        jb::LEFT_STICK => Button::Ls,
        jb::RIGHT_STICK => Button::Rs,
        jb::LEFT_SHOULDER => Button::Lb,
        jb::RIGHT_SHOULDER => Button::Rb,
        jb::DPAD_UP => Button::Up,
        jb::DPAD_DOWN => Button::Down,
        jb::DPAD_LEFT => Button::Left,
        jb::DPAD_RIGHT => Button::Right,
        _ => return None,
    })
}

fn index_of(b: Button) -> Option<i64> {
    Some(match b {
        Button::A => jb::A,
        Button::B => jb::B,
        Button::X => jb::X,
        Button::Y => jb::Y,
        Button::Back => jb::BACK,
        Button::Guide => jb::GUIDE,
        Button::Start => jb::START,
        Button::Ls => jb::LEFT_STICK,
        Button::Rs => jb::RIGHT_STICK,
        Button::Lb => jb::LEFT_SHOULDER,
        Button::Rb => jb::RIGHT_SHOULDER,
        Button::Up => jb::DPAD_UP,
        Button::Down => jb::DPAD_DOWN,
        Button::Left => jb::DPAD_LEFT,
        Button::Right => jb::DPAD_RIGHT,
        _ => return None,
    })
}

fn design(ui: &Ui) -> (i32, i32) {
    let s = Canvas::scaled(ui.size).size;
    (s.x.round() as i32, s.y.round() as i32)
}

fn rect(x: f32, y: f32, w: f32, h: f32) -> Rect {
    Rect::new(x.round() as i32, y.round() as i32, w.round() as i32, h.round() as i32)
}

pub fn points(ui: &Ui, kind: Kind) -> Vec<Point> {
    let (w, h) = design(ui);
    let size = Vec2::new(w as f32, h as f32);
    match kind {
        Kind::None => vec![],
        Kind::Menu => {
            let g = geo(ui.menu.items.len(), size);
            let mut v: Vec<Point> = bar_rects(ui, g.o)
                .into_iter()
                .map(|(h, x, y, w, hh)| Point::new(&format!("head:{}", head_id(h)), rect(x, y, w, hh), head_label(h)))
                .collect();
            v.extend(crate::ui::mouse::row_rects(ui, size).into_iter().map(|(i, (x, y, w, hh))| Point::new(&format!("row:{i}"), rect(x, y, w, hh), &ui.menu.items[i].1)));
            v
        }
        Kind::Dialog => crate::ui::screens::dialog_rects(size, ui.dlg_place.0, ui.dlg_place.1, ui.dlg_place.1)
            .into_iter()
            .enumerate()
            .map(|(i, (x, y, w, hh))| Point::new(&format!("dlg:{i}"), rect(x, y, w, hh), DIALOG_NAMES[i]))
            .collect(),
        Kind::Analysis => {
            let mut v = vec![
                Point::new("take", rect(0.0, 96.0, size.x * 0.7, size.y * 0.5), "Take her"),
                Point::new("next", rect(0.0, size.y * 0.5 + 96.0, size.x * 0.35, 60.0), "Next player"),
                Point::new("close", rect(size.x * 0.35, size.y * 0.5 + 96.0, size.x * 0.35, 60.0), "Back"),
            ];
            let (ax, ay, aw, ah) = crate::ui::screens::ask_rect(size);
            v.push(Point::new("ask", rect(ax, ay, aw, ah), crate::ui::ai::LABEL));
            let tx = size.x * 0.74 + 14.0;
            if let Some(a) = &ui.analysis {
                for (k, d) in a.info.drills.iter().enumerate() {
                    v.push(Point::new(&format!("drill:{k}"), rect(tx - 6.0, size.y - 226.0 + k as f32 * 40.0, size.x - tx - 20.0, 34.0), &d.1));
                }
            }
            v
        }
        Kind::LastGame | Kind::Help => vec![Point::new("close", rect(0.0, 0.0, size.x, size.y), "Back to the menu")],
    }
}

pub const DIALOG_NAMES: [&str; 6] = ["Instant replay", "Next play", "Next practice", "Speed", "Wind", "Offence / defence"];

pub struct UltScreen<'a, 'b> {
    pub ui: &'a mut Ui,
    pub c: &'a mut Ctx<'b>,
    pub dev: i64,
}

impl UltScreen<'_, '_> {
    fn kind(&self) -> Kind {
        kind(self.ui, self.c)
    }
    fn legacy(&mut self, b: Button) -> bool {
        match index_of(b) {
            Some(index) => {
                self.ui.route_screen(self.c, MenuEv::Btn { dev: self.dev, index });
                true
            }
            None => false,
        }
    }
}

impl PadScreen for UltScreen<'_, '_> {
    fn screen(&self) -> Screen {
        let (w, h) = design(self.ui);
        Screen::new(w, h)
    }
    fn points(&self) -> Vec<Point> {
        points(self.ui, self.kind())
    }
    fn activate(&mut self, _seat: i64, point: &str) {
        match (self.kind(), point) {
            (Kind::Menu, p) if p.starts_with("head:") => {
                if let Some(h) = head_of_id(&p[5..]) {
                    let guest = self.ui.menu.guest || !crate::netplay::not_joiner();
                    open_head(self.ui, self.c, h, guest);
                }
            }
            (Kind::Dialog, p) if p.starts_with("dlg:") => {
                if let Ok(i) = p[4..].parse::<usize>() {
                    crate::ui::screens::dialog_click(self.ui, self.c, i);
                }
            }
            (Kind::Menu, p) if p.starts_with("row:") => {
                if let Ok(i) = p[4..].parse::<usize>() {
                    if i < self.ui.menu.items.len() {
                        self.ui.menu.selected = i;
                        let w = self.ui.menu.chosen();
                        menu::choose_then_labels(self.ui, self.c, &w);
                    }
                }
            }
            (Kind::Analysis, "take") => {
                self.legacy(Button::A);
            }
            (Kind::Analysis, "next") => {
                self.legacy(Button::Rb);
            }
            (Kind::Analysis, "close") => {
                self.legacy(Button::B);
            }
            (Kind::Analysis, "ask") => {
                crate::ui::ai::toggle(self.ui);
            }
            (Kind::Analysis, p) if p.starts_with("drill:") => {
                if let (Ok(i), Some(a)) = (p[6..].parse::<usize>(), self.ui.analysis.as_mut()) {
                    a.selected = i;
                }
                self.legacy(Button::X);
            }
            (Kind::LastGame | Kind::Help, _) => {
                self.legacy(Button::A);
            }
            _ => {}
        }
    }
    fn action(&mut self, _seat: i64, b: Button, _repeat: bool) -> bool {
        let used: &[Button] = match self.kind() {
            Kind::Menu => &[Button::Up, Button::Down, Button::Left, Button::Right, Button::A, Button::B, Button::Lb, Button::Rb],
            Kind::Dialog => &[Button::Up, Button::Down, Button::Left, Button::Right, Button::A, Button::B, Button::X, Button::Y, Button::Lb, Button::Rb],
            Kind::Analysis => &[Button::Up, Button::Down, Button::Right, Button::Lb, Button::Rb, Button::A, Button::X, Button::B],
            Kind::LastGame | Kind::Help => &Button::ALL,
            Kind::None => return false,
        };
        used.contains(&b) && self.legacy(b)
    }
    fn screens(&self) -> usize {
        if matches!(self.kind(), Kind::Menu | Kind::Analysis) { 2 } else { 1 }
    }
    fn current_screen(&self) -> usize {
        usize::from(self.kind() == Kind::Analysis)
    }
    fn set_screen(&mut self, i: usize) {
        match (self.kind(), i) {
            (Kind::Menu, 1) => menu::choose(self.ui, self.c, "analysis"),
            (Kind::Analysis, 0) => {
                screens::close_analysis(self.ui, self.c);
                if self.ui.parked.is_none() {
                    self.ui.open_menu(self.c);
                }
            }
            _ => {}
        }
    }
    fn global(&mut self, _seat: i64, g: Global) {
        match g {
            Global::Menu { guest } => match self.kind() {
                Kind::None | Kind::Dialog => self.ui.open_menu_as(self.c, guest),
                _ => {
                    self.legacy(Button::Start);
                }
            },
            Global::Card => {
                if self.kind() == Kind::Menu {
                    menu::choose(self.ui, self.c, "help_sheet");
                }
            }
            Global::Who => self.ui.say("Who is playing: hold LB and RB during play"),
        }
    }
}

pub fn route(ui: &mut Ui, c: &mut Ctx, ev: &MenuEv) -> bool {
    let (dev, index) = match *ev {
        MenuEv::Key { .. } => {
            ui.layer.shown = None;
            return false;
        }
        MenuEv::Stick { dev, x, y } => {
            stick(ui, c, dev, x, y, Instant::now());
            return true;
        }
        MenuEv::PadRaw { dev, index } if [jb::BACK, jb::LEFT_STICK, jb::RIGHT_STICK].contains(&index) => (dev, index),
        MenuEv::Btn { dev, index } if ![jb::BACK, jb::LEFT_STICK, jb::RIGHT_STICK].contains(&index) => (dev, index),
        _ => return false,
    };
    press(ui, c, dev, index, Instant::now())
}

pub fn stick(ui: &mut Ui, c: &mut Ctx, dev: i64, x: f32, y: f32, now: Instant) {
    if kind(ui, c) == Kind::None {
        return;
    }
    let guest = !crate::netplay::not_joiner() || c.h.binds_is_second(dev);
    let mut d = ui.layer.take(dev, guest);
    let e = iq_pad::dev::stick_event(&dev.to_string(), x, y);
    {
        let mut scr = UltScreen { ui, c, dev };
        d.press(&mut scr, &e, now);
    }
    ui.layer.put(dev, d);
}

pub fn grid_elsewhere(second: bool) -> bool {
    second && crate::second_view::OPEN.load(std::sync::atomic::Ordering::Relaxed)
}

pub fn press(ui: &mut Ui, c: &mut Ctx, dev: i64, index: i64, now: Instant) -> bool {
    if kind(ui, c) == Kind::None {
        return false;
    }
    let Some(b) = button_of(index) else { return false };
    if b == DEFAULT.open && grid_elsewhere(c.h.binds_is_second(dev)) && !ui.layer.dispatcher(dev).is_some_and(|d| d.grid_open()) {
        return true;
    }
    let guest = !crate::netplay::not_joiner() || c.h.binds_is_second(dev);
    let mut d = ui.layer.take(dev, guest);
    let e = PadEvent { pad: dev.to_string(), name: b.name().to_string(), repeat: false };
    let used = {
        let mut scr = UltScreen { ui, c, dev };
        d.press(&mut scr, &e, now)
    };
    ui.layer.put(dev, d);
    ui.layer.shown = Some(dev);
    used
}

pub fn tick(ui: &mut Ui, c: &mut Ctx) {
    if kind(ui, c) == Kind::None {
        for s in &mut ui.layer.seats {
            s.d.grid = None;
        }
        return;
    }
    let devs: Vec<i64> = ui.layer.seats.iter().map(|s| s.dev).collect();
    for dev in devs {
        let guest = !crate::netplay::not_joiner() || c.h.binds_is_second(dev);
        let mut d = ui.layer.take(dev, guest);
        {
            let mut scr = UltScreen { ui, c, dev };
            d.tick(&mut scr, Instant::now());
        }
        ui.layer.put(dev, d);
    }
}

pub fn rings(ui: &Ui, c: &Ctx) -> Vec<Ring> {
    let k = kind(ui, c);
    if k == Kind::None {
        return vec![];
    }
    let pts = points(ui, k);
    let (w, h) = design(ui);
    let window = Rect::new(0, 0, w, h);
    let mut out = vec![];
    for s in &ui.layer.seats {
        if let Some(g) = &s.d.grid {
            out.extend(g.rings(window, &pts, s.d.colour, &s.d.label));
        } else if ui.layer.shown == Some(s.dev) {
            let want = match k {
                Kind::Menu => Some(format!("row:{}", ui.menu.selected)),
                Kind::Dialog => Some(format!("dlg:{}", ui.dlg_sel)),
                Kind::Analysis => ui.analysis.as_ref().map(|a| format!("drill:{}", a.selected)),
                _ => None,
            };
            if let Some(p) = want.and_then(|id| pts.iter().find(|p| p.id == id)) {
                out.push(Ring { rect: p.rect, colour: s.d.colour, label: s.d.label.clone(), kind: RingKind::Focus });
            }
        }
    }
    out
}

pub fn hint(ui: &Ui, c: &Ctx) -> Option<String> {
    let k = kind(ui, c);
    if k == Kind::None {
        return None;
    }
    let (w, h) = design(ui);
    let window = Rect::new(0, 0, w, h);
    for s in &ui.layer.seats {
        if let Some(g) = &s.d.grid {
            let mut t = g.hint(window, &points(ui, k));
            if !s.d.note.is_empty() {
                t = format!("{}  {t}", s.d.note);
            }
            return Some(t);
        }
    }
    if c.h.devices.is_empty() || !c.h.hint_kind().is_pad() {
        return None;
    }
    Some(iq_pad::grid::HINT_OPEN.to_string())
}

pub fn draw_hint(cv: &mut Canvas, text: &str) {
    let (w, h) = (cv.size.x, cv.size.y);
    cv.rect(0.0, h - 28.0, w, 28.0, Color::srgba(0.0, 0.0, 0.0, 0.72));
    cv.fit(0.0, h - 8.0, text, Align::Center, w - 40.0, 16.0, Color::srgb(0.9, 0.95, 0.9));
}

fn col(rgb: u32, a: f32) -> Color {
    Color::srgba(((rgb >> 16) & 255) as f32 / 255.0, ((rgb >> 8) & 255) as f32 / 255.0, (rgb & 255) as f32 / 255.0, a)
}

pub fn draw_rings(cv: &mut Canvas, rings: &[Ring]) {
    let k = 1.0;
    for r in rings {
        let (x, y, w, h) = (r.rect.x as f32, r.rect.y as f32, r.rect.w as f32, r.rect.h as f32);
        match r.kind {
            RingKind::Focus | RingKind::Frame => {
                cv.frame(x - 5.0, y - 5.0, w + 10.0, h + 10.0, col(r.colour, 0.25), 6.0 * k);
                cv.frame(x - 2.0, y - 2.0, w + 4.0, h + 4.0, col(r.colour, 1.0), iq_pad::ring::WIDTH * k);
                if !r.label.is_empty() {
                    let tw = measure(&r.label, 13.0) + 14.0;
                    cv.rect(x - 2.0, y - 22.0, tw, 20.0, col(r.colour, 1.0));
                    cv.text(x - 2.0, y - 7.0, tw, &r.label, 13.0, Color::WHITE, Align::Center);
                }
            }
            RingKind::Section => {
                cv.frame(x, y, w, h, Color::srgba(1.0, 1.0, 1.0, 0.55), 1.0 * k);
                cv.rect(x + 4.0, y + 4.0, 40.0, 40.0, Color::srgba(0.0, 0.0, 0.0, 0.55));
                cv.text(x + 4.0, y + 36.0, 40.0, &r.label, 28.0, Color::WHITE, Align::Center);
            }
            RingKind::Chosen => {
                cv.rect(x, y, w, h, col(r.colour, 0.22));
                cv.frame(x, y, w, h, col(r.colour, 1.0), 5.0 * k);
                cv.frame(x + 5.0, y + 5.0, w - 10.0, h - 10.0, Color::WHITE, 2.0 * k);
                cv.rect(x + 8.0, y + 8.0, 56.0, 56.0, Color::srgba(0.0, 0.0, 0.0, 0.7));
                cv.text(x + 8.0, y + 52.0, 56.0, &r.label, 40.0, Color::WHITE, Align::Center);
            }
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct SeatPlace {
    pub screen: usize,
    pub sound: String,
}

pub fn seat_places(plan: &iq_sgwplay::seats::Plan) -> Vec<SeatPlace> {
    let here: Vec<&iq_sgwplay::seats::Seat> = plan.seats.iter().filter(|s| s.kind == "here").collect();
    let first = here.first().map_or(0, |s| s.screen.max(0) as usize);
    here.iter().map(|s| SeatPlace { screen: if plan.share_screen { first } else { s.screen.max(0) as usize }, sound: s.sound.clone() }).collect()
}

pub type Candidate = (String, i32, i32);

fn norm(name: &str) -> String {
    name.to_ascii_lowercase().replace("-a-", "-").replace(['-', '_', ' '], "")
}

pub fn pick_monitor(lobby: &[iq_sgwplay::screens::Monitor], screen: usize, cands: &[Candidate]) -> Option<usize> {
    if let Some(t) = lobby.get(screen) {
        if let Some(i) = cands.iter().position(|c| c.1 as i64 == t.x && c.2 as i64 == t.y) {
            return Some(i);
        }
        if !t.name.is_empty() {
            if let Some(i) = cands.iter().position(|c| norm(&c.0) == norm(&t.name)) {
                return Some(i);
            }
        }
    }
    let mut order: Vec<usize> = (0..cands.len()).collect();
    order.sort_by_key(|&i| (cands[i].1, cands[i].2));
    order.get(screen).copied()
}

pub fn lobby_monitors() -> &'static Vec<iq_sgwplay::screens::Monitor> {
    static M: std::sync::OnceLock<Vec<iq_sgwplay::screens::Monitor>> = std::sync::OnceLock::new();
    M.get_or_init(iq_sgwplay::screens::monitors)
}

pub fn local_plan() -> Option<&'static iq_sgwplay::seats::Plan> {
    static P: std::sync::OnceLock<Option<iq_sgwplay::seats::Plan>> = std::sync::OnceLock::new();
    P.get_or_init(|| iq_sgwplay::seats::plan_from_env().filter(|p| p.mode == "local")).as_ref()
}

fn here_seats(plan: &iq_sgwplay::seats::Plan) -> Vec<&iq_sgwplay::seats::Seat> {
    plan.seats.iter().filter(|s| s.kind == "here").collect()
}

pub fn plan_windows(plan: Option<&iq_sgwplay::seats::Plan>) -> Option<usize> {
    let plan = plan?;
    if here_seats(plan).len() < 2 {
        return None;
    }
    Some(if plan.share_screen { 1 } else { 2 })
}

pub fn plan_seat_team(plan: Option<&iq_sgwplay::seats::Plan>, seat: usize) -> Option<i64> {
    here_seats(plan?).get(seat).map(|s| s.index.clamp(0, 1))
}

pub fn plan_seat_name(plan: Option<&iq_sgwplay::seats::Plan>, seat: usize) -> Option<String> {
    here_seats(plan?).get(seat).map(|s| s.name.trim().to_string()).filter(|n| !n.is_empty())
}

pub fn plan_team_name(plan: Option<&iq_sgwplay::seats::Plan>, t: i64) -> Option<String> {
    here_seats(plan?).into_iter().find(|s| s.index == t).map(|s| s.name.trim().to_string()).filter(|n| !n.is_empty())
}

pub fn team_word(m: &vu_sim::match_::Match, t: i64) -> String {
    plan_team_name(local_plan(), t).unwrap_or_else(|| m.names[t.clamp(0, 1) as usize].clone())
}

pub fn plan_seats_note(plan: Option<&iq_sgwplay::seats::Plan>) -> Option<String> {
    let here = here_seats(plan?);
    if here.len() < 2 {
        return None;
    }
    let parts: Vec<String> = here
        .iter()
        .map(|s| {
            let who = if s.name.trim().is_empty() { format!("Player {}", s.index.max(0) + 1) } else { s.name.trim().to_string() };
            format!("{who}: {}", if s.device == "keyboard" { "keyboard and mouse" } else { "gamepad" })
        })
        .collect();
    Some(parts.join("    "))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::input::Human;

    fn world() -> (Ui, Human, crate::sim::Sim, crate::camera::CameraRig) {
        static HERMETIC: std::sync::Once = std::sync::Once::new();
        HERMETIC.call_once(|| {
            let cfg_home = std::env::temp_dir().join(format!("vu_padlayer_cfg_{}", std::process::id()));
            std::fs::create_dir_all(&cfg_home).unwrap();
            unsafe { std::env::set_var("XDG_CONFIG_HOME", &cfg_home) };
        });
        let cfg = crate::args::init(true);
        let dir = std::env::temp_dir().join(format!("vu_padlayer_{}_{:?}", std::process::id(), std::thread::current().id()));
        std::fs::create_dir_all(&dir).unwrap();
        let mut ui = Ui::new(dir);
        ui.size = Vec2::new(1600.0, 900.0);
        (ui, Human::new(cfg), crate::sim::build_sim(1), crate::camera::CameraRig::default())
    }

    fn letters(nodes: &[MenuNode]) -> Vec<String> {
        nodes.iter().filter(|n| !n.separator).map(|n| mnemonic_parts(&n.text).1.to_lowercase()).collect()
    }
    fn unique(v: &[String]) -> bool {
        let given: Vec<&String> = v.iter().filter(|l| !l.is_empty()).collect();
        let mut u = given.clone();
        u.sort();
        u.dedup();
        u.len() == given.len()
    }

        #[test]
    fn alt_letters_are_unique_in_every_menu() {
        for guest in [false, true] {
            let (b, heads) = bar(guest);
            assert_eq!(b.len(), heads.len());
            assert!(unique(&letters(&b)), "headings: {:?}", letters(&b));
        }
        let to = |l: &[(&str, &str)]| l.iter().map(|(a, b)| (a.to_string(), b.to_string())).collect::<Vec<_>>();
        for (name, page) in [("main", menu::MAIN), ("settings", menu::SETTINGS), ("help", menu::HELP), ("seat", menu::SEAT_JOINED), ("seat2", menu::SEAT_LOCAL), ("practice", menu::TEAM_LINES), ("two", menu::TWO_LINES)] {
            let nodes = page_nodes(&to(page));
            assert!(unique(&letters(&nodes)), "{name}: {:?}", letters(&nodes));
            if page.len() <= 24 {
                assert!(letters(&nodes).iter().all(|l| !l.is_empty()), "{name}: a row has no letter: {:?}", letters(&nodes));
            }
        }
    }

    #[test]
    fn alt_letter_opens_the_right_menu_and_a_letter_runs_a_row() {
        let (mut ui, mut h, mut sim, mut cam) = world();
        let mut c = Ctx { h: &mut h, sim: &mut sim, cam: &mut cam };
        let (b, heads) = bar(false);
        let letter_of_head = |hd: Head| {
            let i = heads.iter().position(|x| *x == hd).unwrap();
            mnemonic_parts(&b[i].text).1.to_lowercase().chars().next().unwrap()
        };
        ui.open_menu(&mut c);
        let ls = letter_of_head(Head::Settings);
        assert_eq!(ls, 's');
        ui.route_screen(&mut c, MenuEv::Key { code: 83, ctrl: false, shift: false, alt: true });
        assert_eq!(ui.menu.page, "settings", "Alt+S opens Settings");
        let lh = letter_of_head(Head::Help);
        ui.route_screen(&mut c, MenuEv::Key { code: lh.to_ascii_uppercase() as i64, ctrl: false, shift: false, alt: true });
        assert_eq!(ui.menu.page, "help");
        let nodes = page_nodes(&ui.menu.items);
        let i = ui.menu.items.iter().position(|(id, _)| id == "pad_test").unwrap();
        let l = mnemonic_parts(&nodes[i].text).1.to_uppercase().chars().next().unwrap();
        ui.route_screen(&mut c, MenuEv::Key { code: l as i64, ctrl: false, shift: false, alt: false });
        assert!(ui.pad_test.is_some(), "the letter ran the row");
    }

    #[test]
    fn alt_and_a_rows_underlined_letter_runs_that_row_on_every_page() {
        let (mut ui, mut h, mut sim, mut cam) = world();
        let mut c = Ctx { h: &mut h, sim: &mut sim, cam: &mut cam };
        ui.open_menu(&mut c);
        let (b, heads) = bar(false);
        let head_of = |l: &str| iq_pad::menu::menu_of_letter(&b, l).map(|i| heads[i]);
        for head in [Head::Play, Head::Settings, Head::Help] {
            open_head(&mut ui, &mut c, head, false);
            let page = ui.menu.page.clone();
            let nodes = page_nodes(&ui.menu.items);
            let mut rows_by_alt = 0;
            for (i, n) in nodes.iter().enumerate() {
                let l = mnemonic_parts(&n.text).1.to_lowercase();
                let Some(ch) = l.chars().next() else { continue };
                let want = match head_of(&l) {
                    Some(hd) if page_of(hd) != page_of(head) => AltTarget::Head(hd),
                    _ => AltTarget::Row(i),
                };
                assert_eq!(alt_target(&ui, ch), want, "{page}: Alt+{l} on row {:?}", ui.menu.items[i]);
                rows_by_alt += (want == AltTarget::Row(i)) as usize;
            }
            let lettered = nodes.iter().filter(|n| !n.separator && !mnemonic_parts(&n.text).1.is_empty()).count();
            assert!(rows_by_alt * 2 > lettered, "{page}: {rows_by_alt} of {lettered} rows by Alt");
        }
        open_head(&mut ui, &mut c, Head::Play, false);
        let used: Vec<String> = page_nodes(&ui.menu.items).iter().map(|n| mnemonic_parts(&n.text).1.to_lowercase()).chain(letters(&b)).collect();
        if let Some(free) = ('a'..='z').find(|ch| !used.contains(&ch.to_string())) {
            assert_eq!(alt_target(&ui, free), AltTarget::Nothing, "Alt+{free}");
        }
    }

    #[test]
    fn alt_letter_runs_a_row_through_the_menu_and_alt_alone_does_nothing() {
        fn help_world() -> (Ui, Human, crate::sim::Sim, crate::camera::CameraRig) {
            let (mut ui, mut h, mut sim, mut cam) = world();
            let mut c = Ctx { h: &mut h, sim: &mut sim, cam: &mut cam };
            ui.open_menu(&mut c);
            open_head(&mut ui, &mut c, Head::Help, false);
            (ui, h, sim, cam)
        }
        let after = |alt: bool, code: i64| {
            let (mut ui, mut h, mut sim, mut cam) = help_world();
            let mut c = Ctx { h: &mut h, sim: &mut sim, cam: &mut cam };
            ui.route_screen(&mut c, MenuEv::Key { code, ctrl: false, shift: false, alt });
            (ui.menu.page.clone(), ui.menu.selected, ui.pad_test.is_some(), ui.text_box.is_some(), ui.menu.visible, ui.help_open)
        };
        let (ui, ..) = help_world();
        assert_eq!(ui.menu.page, "help");
        let before = (ui.menu.page.clone(), ui.menu.selected, false, ui.text_box.is_some(), ui.menu.visible, ui.help_open);
        assert_eq!(after(true, 4194328), before, "Alt alone changed the menu");
        let nodes = page_nodes(&ui.menu.items);
        let (mut n, mut seen) = (0, 0);
        for (i, node) in nodes.iter().enumerate() {
            let l = mnemonic_parts(&node.text).1.to_uppercase();
            let Some(ch) = l.chars().next() else { continue };
            if alt_target(&ui, ch.to_ascii_lowercase()) != AltTarget::Row(i) || ["quit", "log"].contains(&ui.menu.items[i].0.as_str()) {
                continue;
            }
            let plain = after(false, ch as i64);
            seen += (plain != before) as usize;
            assert_eq!(after(true, ch as i64), plain, "Alt+{ch} did what {ch} does ({:?})", ui.menu.items[i]);
            n += 1;
        }
        assert!(n >= 2 && seen >= 1, "only {n} Help rows tried, {seen} with a change seen");
    }

    #[test]
    fn the_instant_replay_runs_from_the_menu_and_has_its_controls() {
        use crate::ui::record::{replay_input, SEEK};
        let (mut ui, mut h, mut sim, mut cam) = world();
        let mut c = Ctx { h: &mut h, sim: &mut sim, cam: &mut cam };
        for _ in 0..240 {
            c.sim.tick();
            ui.replay.record(&mut c.sim.m);
        }
        assert!(ui.replay.frames.len() > 30);
        ui.open_menu(&mut c);
        assert!(ui.menu.items.iter().any(|(id, _)| id == "replay_now"), "the main menu has the replay row");
        let before = c.h.out.replay;
        menu::choose(&mut ui, &mut c, "replay_now");
        assert_eq!(c.h.out.replay, before + 1, "the row asks for the replay, as R and R3 do");
        assert!(!ui.menu.visible, "the menu closes");
        crate::ui::screens::screens_tick(&mut ui, &mut c);
        assert!(ui.replay.playing, "the replay runs");
        assert!(crate::headset::replaying(), "the headset view stands aside while it plays");
        replay_input(&mut ui, &mut c, MenuEv::Key { code: crate::ui::KEY_SPACE, ctrl: false, shift: false, alt: false });
        assert!(ui.replay.paused);
        let at = ui.replay.cursor;
        replay_input(&mut ui, &mut c, MenuEv::Key { code: crate::ui::KEY_RIGHT, ctrl: false, shift: false, alt: false });
        assert!((ui.replay.cursor - at - SEEK).abs() < 1e-9 || ui.replay.cursor > at);
        replay_input(&mut ui, &mut c, MenuEv::Key { code: crate::ui::KEY_UP, ctrl: false, shift: false, alt: false });
        assert_eq!(ui.replay.rate_i, 1, "slower");
        replay_input(&mut ui, &mut c, MenuEv::Key { code: crate::ui::KEY_C, ctrl: false, shift: false, alt: false });
        assert_eq!(ui.replay.manual, Some(1), "the next camera");
        replay_input(&mut ui, &mut c, MenuEv::Key { code: crate::ui::KEY_R, ctrl: false, shift: false, alt: false });
        for _ in 0..40 {
            crate::ui::screens::screens_tick(&mut ui, &mut c);
        }
        assert!(!ui.replay.playing, "R again leaves it");
        assert!(!crate::headset::replaying());
    }

    #[test]
    fn the_physics_demo_has_its_own_controls_and_a_key_does_not_skip_it() {
        use crate::ui::screens::{intro_input, start_demo, Run};
        let key = |code: i64| MenuEv::Key { code, ctrl: false, shift: false, alt: false };
        let (mut ui, mut h, mut sim, mut cam) = world();
        let mut c = Ctx { h: &mut h, sim: &mut sim, cam: &mut cam };
        start_demo(&mut ui, &mut c);
        assert!(ui.intro.is_some());
        intro_input(&mut ui, &mut c, key(65));
        assert!(ui.intro.is_some(), "any key no longer skips the demo");
        intro_input(&mut ui, &mut c, key(crate::ui::KEY_SPACE));
        assert!(ui.intro.as_ref().unwrap().paused);
        intro_input(&mut ui, &mut c, key(crate::ui::KEY_C));
        assert_eq!(ui.intro.as_ref().unwrap().view, 1);
        intro_input(&mut ui, &mut c, key(crate::ui::KEY_RIGHT));
        let lefty = matches!(&ui.intro.as_ref().unwrap().run, Run::Demo(x) if x.lefty);
        assert!(lefty, "Right: the other hand's throw");
        assert!(!ui.intro.as_ref().unwrap().paused, "a new throw runs");
        intro_input(&mut ui, &mut c, key(crate::ui::KEY_ESCAPE));
        assert!(ui.intro.is_none(), "Esc leaves");
    }

    #[test]
    fn a_guests_start_opens_the_seat_menu_with_no_host_command() {
        let (mut ui, mut h, mut sim, mut cam) = world();
        let mut c = Ctx { h: &mut h, sim: &mut sim, cam: &mut cam };
        ui.menu.visible = false;
        let mut d = Dispatcher::new(1, false, 0x2f6fd6, "Pad 2", DEFAULT);
        let e = PadEvent { pad: "7".into(), name: "start".into(), repeat: false };
        {
            let mut scr = UltScreen { ui: &mut ui, c: &mut c, dev: 7 };
            assert!(d.press(&mut scr, &e, Instant::now()));
        }
        assert!(ui.menu.visible && ui.menu.guest);
        let ids: Vec<&str> = ui.menu.items.iter().map(|i| i.0.as_str()).collect();
        for host in ["quit", "match", "practice", "pickup", "settings", "multiplayer", "net_off", "watch", "net_host", "swap_pads", "resume_match", "calibrate"] {
            assert!(!ids.contains(&host), "{host} is a host command: {ids:?}");
        }
        assert!(ids.contains(&"leave_seat") && ids.contains(&"help_sheet") && ids.contains(&"text_size") && ids.contains(&"resume"), "{ids:?}");
        ui.close_menu(&mut c);
        let mut d = Dispatcher::new(0, true, 0x2e9d48, "Pad 1", DEFAULT);
        {
            let mut scr = UltScreen { ui: &mut ui, c: &mut c, dev: 0 };
            d.press(&mut scr, &e, Instant::now());
        }
        assert!(ui.menu.visible && !ui.menu.guest);
        assert!(ui.menu.items.iter().any(|i| i.0 == "quit"));
    }

    fn seat_two(c: &mut Ctx) {
        use vu_sim::var::{Arr, Dict, Var};
        let m = &mut c.sim.m;
        m.human_team = 0;
        m.human_team2 = 1;
        let seats = Arr::new();
        for t in [0i64, 1] {
            let d = Dict::new();
            d.set("team", t);
            d.set("slot", 3i64);
            d.set("line", "both");
            seats.push(Var::Dict(d));
        }
        m.seats = seats;
        m.refresh_seats();
        m.switch_human();
        let h = |src: &'static str, team: i64, seat: i64| crate::pick::PickHuman {
            src,
            name: src.into(),
            lead: src,
            pick: Some(crate::pick::Entry { team, slot: 3, line: "both" }),
            ring: None,
            seat,
            flick: false,
            col: Color::WHITE,
            team: None,
            colour: String::new(),
        };
        c.h.pick.humans = vec![h("pad1", 0, 0), h("pad2", 1, 1)];
        c.h.pad2.team = 1;
    }

    #[test]
    fn the_second_players_leave_gives_her_seat_back_and_closes_the_menu() {
        for by_pad in [true, false] {
            let (mut ui, mut h, mut sim, mut cam) = world();
            let mut c = Ctx { h: &mut h, sim: &mut sim, cam: &mut cam };
            seat_two(&mut c);
            assert!(c.sim.m.two_players() && c.sim.m.seats.len() == 2);
            ui.menu.visible = false;
            let mut d = Dispatcher::new(1, false, 0x2f6fd6, "Pad 2", DEFAULT);
            let ev = |name: &str| PadEvent { pad: "7".into(), name: name.into(), repeat: false };
            {
                let mut scr = UltScreen { ui: &mut ui, c: &mut c, dev: 7 };
                assert!(d.press(&mut scr, &ev("start"), Instant::now()));
            }
            assert!(ui.menu.visible && ui.menu.guest);
            let leave = ui.menu.items.iter().position(|(id, _)| id == "leave_seat").unwrap();
            if by_pad {
                for _ in 0..leave {
                    let mut scr = UltScreen { ui: &mut ui, c: &mut c, dev: 7 };
                    d.press(&mut scr, &ev("down"), Instant::now());
                }
                assert_eq!(ui.menu.chosen(), "leave_seat");
                let mut scr = UltScreen { ui: &mut ui, c: &mut c, dev: 7 };
                d.press(&mut scr, &ev("a"), Instant::now());
            } else {
                ui.menu.selected = leave;
                ui.route_screen(&mut c, MenuEv::Key { code: crate::ui::KEY_ENTER, ctrl: false, shift: false, alt: false });
            }
            assert!(!ui.menu.visible, "the menu closes (by pad: {by_pad})");
            assert!(!ui.menu.guest);
            let m = &c.sim.m;
            assert!(!m.two_players(), "one player again");
            assert_eq!(m.seats.len(), 1, "her seat is the computer's again");
            assert_eq!(m.seats.at(0).dict().at("team").i(), 0, "the first player keeps hers");
            assert_eq!(c.h.pick.humans[1].seat, -1);
            assert!(c.h.pick.humans[1].pick.is_none());
            assert_eq!(c.h.pad2.team, -1, "pad 2 plays no team");
            assert_eq!(c.h.pick.humans[0].seat, 0);
        }
    }

    fn press_btn(ui: &mut Ui, c: &mut Ctx, index: i64) -> bool {
        press(ui, c, 0, index, Instant::now())
    }

    #[test]
    fn the_dpad_moves_the_ring_over_the_rows_and_a_runs_the_row() {
        let (mut ui, mut h, mut sim, mut cam) = world();
        let mut c = Ctx { h: &mut h, sim: &mut sim, cam: &mut cam };
        ui.open_menu(&mut c);
        ui.menu.show_main();
        ui.menu.selected = 0;
        assert!(press_btn(&mut ui, &mut c, jb::DPAD_DOWN));
        assert_eq!(ui.menu.selected, 1);
        let r = rings(&ui, &c);
        assert_eq!(r.len(), 1);
        assert_eq!(r[0].kind, RingKind::Focus);
        let pts = points(&ui, Kind::Menu);
        assert_eq!(r[0].rect, pts.iter().find(|p| p.id == "row:1").unwrap().rect, "the ring is over the chosen row");
        press_btn(&mut ui, &mut c, jb::DPAD_DOWN);
        let r2 = rings(&ui, &c);
        assert!(r2[0].rect.y > r[0].rect.y, "the ring moved down with the d-pad");
        let at = ui.menu.items.iter().position(|(id, _)| id == "settings").unwrap();
        ui.menu.selected = at;
        press_btn(&mut ui, &mut c, jb::A);
        assert_eq!(ui.menu.page, "settings");
        press_btn(&mut ui, &mut c, jb::B);
        assert_eq!(ui.menu.page, "main");
    }

    fn window_of(ui: &Ui) -> Rect {
        let (w, h) = design(ui);
        Rect::new(0, 0, w, h)
    }

    fn r3(ui: &mut Ui, c: &mut Ctx) -> bool {
        press(ui, c, 0, jb::RIGHT_STICK, Instant::now())
    }

    fn grid_of(ui: &Ui) -> Option<iq_pad::grid::PointGrid> {
        ui.layer.dispatcher(0).and_then(|d| d.grid.clone())
    }

    fn point_at(ui: &mut Ui, c: &mut Ctx, d: u8) {
        let t = Instant::now();
        let before = grid_of(ui).expect("the grid is open").cell;
        stick(ui, c, 0, -1.0, 1.0, t);
        stick(ui, c, 0, 0.0, 0.0, t);
        assert_eq!(grid_of(ui).unwrap().cell, before, "the stick moves nothing");
        for b in iq_pad::grid::dpad_path(before, d) {
            let k = match b {
                Button::Up => jb::DPAD_UP,
                Button::Down => jb::DPAD_DOWN,
                Button::Left => jb::DPAD_LEFT,
                _ => jb::DPAD_RIGHT,
            };
            press_btn(ui, c, k);
        }
        assert_eq!(grid_of(ui).unwrap().cell, d);
    }

    fn step_to_and_click(ui: &mut Ui, c: &mut Ctx, kind: Kind, id: &str) {
        let pts = points(ui, kind);
        let w = window_of(ui);
        let g = grid_of(ui).expect("the grid is open");
        let here = g.current_points(w, &pts);
        let n = here.iter().position(|p| p.id == id).unwrap_or_else(|| panic!("{id} is not in the cell: {:?}", here.iter().map(|p| &p.id).collect::<Vec<_>>()));
        press_btn(ui, c, jb::A);
        for _ in 0..n {
            press_btn(ui, c, jb::DPAD_RIGHT);
        }
        assert_eq!(grid_of(ui).unwrap().chosen(w, &pts).unwrap().id, id);
        press_btn(ui, c, jb::A);
    }

    fn cell_holding(pts: &[Point], area: Rect, id: &str) -> u8 {
        (1..=9u8).find(|d| iq_pad::grid::points_of(pts, iq_pad::fallback::ninth(area, *d)).iter().any(|p| p.id == id)).unwrap()
    }

    #[test]
    fn r3_opens_the_grid_the_stick_points_at_every_cell_and_the_dpad_and_a_click() {
        let (mut ui, mut h, mut sim, mut cam) = world();
        let mut c = Ctx { h: &mut h, sim: &mut sim, cam: &mut cam };
        ui.open_menu(&mut c);
        ui.menu.show_main();
        assert!(grid_of(&ui).is_none());
        assert!(r3(&mut ui, &mut c));
        let g = grid_of(&ui).expect("R3 opens the grid");
        assert_eq!(g.cell, 5, "it starts on the middle cell");
        assert_eq!(rings(&ui, &c).iter().filter(|r| r.kind == RingKind::Section || r.kind == RingKind::Chosen).count(), 9, "nine cells are drawn");
        for d in [1u8, 2, 3, 4, 6, 7, 8, 9, 5] {
            point_at(&mut ui, &mut c, d);
            assert_eq!(grid_of(&ui).unwrap().cell, d, "the stick points at cell {d}");
            let chosen = rings(&ui, &c).into_iter().find(|r| r.kind == RingKind::Chosen).unwrap();
            assert_eq!(chosen.label, d.to_string());
        }
        let w = window_of(&ui);
        let help = format!("row:{}", ui.menu.items.iter().position(|(id, _)| id == "help").unwrap());
        let pts = points(&ui, Kind::Menu);
        let cell = cell_holding(&pts, w, &help);
        point_at(&mut ui, &mut c, cell);
        step_to_and_click(&mut ui, &mut c, Kind::Menu, &help);
        assert_eq!(ui.menu.page, "help", "A on the chosen point clicked it");
        assert!(grid_of(&ui).is_none(), "the click closed the grid");
        ui.menu.show_main();
        assert!(r3(&mut ui, &mut c));
        point_at(&mut ui, &mut c, cell);
        assert!(press(&mut ui, &mut c, 0, jb::LEFT_STICK, Instant::now()));
        assert_eq!(grid_of(&ui).unwrap().depth(), 1);
        let sub = cell_holding(&pts, iq_pad::fallback::ninth(w, cell), &help);
        point_at(&mut ui, &mut c, sub);
        assert_eq!(grid_of(&ui).unwrap().cell, sub);
        assert!(rings(&ui, &c).iter().any(|r| r.kind == RingKind::Frame), "the parent cell is framed at level 2");
        step_to_and_click(&mut ui, &mut c, Kind::Menu, &help);
        assert_eq!(ui.menu.page, "help", "level 2 reached it too");
        ui.menu.show_main();
        r3(&mut ui, &mut c);
        press(&mut ui, &mut c, 0, jb::LEFT_STICK, Instant::now());
        press_btn(&mut ui, &mut c, jb::B);
        assert_eq!(grid_of(&ui).unwrap().depth(), 0, "B: back one step");
        press_btn(&mut ui, &mut c, jb::B);
        assert!(grid_of(&ui).is_none(), "B again closes");
        r3(&mut ui, &mut c);
        assert!(grid_of(&ui).is_some());
        r3(&mut ui, &mut c);
        assert!(grid_of(&ui).is_none(), "R3 again closes");
        assert_eq!(ui.menu.page, "main", "nothing was clicked by opening and closing");
    }

    #[test]
    fn the_second_players_r3_opens_no_grid_here_when_they_have_a_window_of_their_own() {
        assert!(!grid_elsewhere(false));
        crate::second_view::OPEN.store(true, std::sync::atomic::Ordering::Relaxed);
        assert!(grid_elsewhere(true) && !grid_elsewhere(false));
        crate::second_view::OPEN.store(false, std::sync::atomic::Ordering::Relaxed);
        assert!(!grid_elsewhere(true), "one shared window: the second player's grid is drawn here");
    }

    #[test]
    fn the_hint_line_says_r3_point_in_a_menu_and_the_grids_keys_while_open_and_nothing_in_play() {
        let (mut ui, mut h, mut sim, mut cam) = world();
        let mut c = Ctx { h: &mut h, sim: &mut sim, cam: &mut cam };
        ui.menu.visible = false;
        assert_eq!(hint(&ui, &c), None, "no screen up: no hint");
        ui.open_menu(&mut c);
        assert_eq!(hint(&ui, &c), None, "no pad plugged in: no pick mode hint");
        c.h.push_pad_button(0, jb::A, false);
        c.h.drive(&mut c.sim.m);
        assert!(!c.h.devices.is_empty(), "a pad is plugged in now");
        c.h.keyboard = true;
        assert_eq!(hint(&ui, &c), None, "PO 12-17: a keyboard player is not offered the pad's R3");
        c.h.keyboard = false;
        assert_eq!(hint(&ui, &c).as_deref(), Some(iq_pad::grid::HINT_OPEN));
        r3(&mut ui, &mut c);
        let t = hint(&ui, &c).unwrap();
        assert!(t.contains("D-pad: choose square") && t.contains("L3"), "{t}");
        r3(&mut ui, &mut c);
        ui.close_menu(&mut c);
        assert_eq!(hint(&ui, &c), None, "the menu closed: no hint");
    }

    #[test]
    fn in_live_play_r3_and_l3_keep_their_play_meanings_and_open_no_grid() {
        let (mut ui, mut h, mut sim, mut cam) = world();
        h.keyboard = false;
        ui.menu.visible = false;
        h.pad.scheme = "full".into();
        let mut c = Ctx { h: &mut h, sim: &mut sim, cam: &mut cam };
        c.sim.m.start_pickup(false);
        assert!(!ui.modal() && !c.h.menu_up && !c.h.dialog_up, "live play: no screen up");
        assert_eq!(kind(&ui, &c), Kind::None);
        c.h.push_pad_button(0, jb::RIGHT_STICK, true);
        c.h.push_pad_axis(0, crate::bindings::ja::RIGHT_X, 0.9);
        c.h.push_pad_axis(0, crate::bindings::ja::RIGHT_Y, 0.9);
        c.h.push_pad_button(0, jb::LEFT_STICK, true);
        c.h.drive(&mut c.sim.m);
        assert!(c.h.menu_q.is_empty(), "nothing reached the menu queue");
        assert!(c.h.pad.r3_down && c.h.pad.l3_down, "R3 and L3 are the play commands' (a call or the replay; the mark or the ribbon)");
        ui.pump(&mut c);
        assert!(ui.layer.seats.iter().all(|s| s.d.grid.is_none()), "no grid opened");
        assert!(rings(&ui, &c).is_empty() && hint(&ui, &c).is_none(), "nothing drawn, no hint");
        assert!(!press(&mut ui, &mut c, 0, jb::RIGHT_STICK, Instant::now()));
        assert!(ui.layer.dispatcher(0).is_none_or(|d| d.grid.is_none()));
    }

    #[test]
    fn in_live_play_on_the_simple_set_r3_is_the_call_or_replay_and_opens_no_grid() {
        let (mut ui, mut h, mut sim, mut cam) = world();
        h.keyboard = false;
        ui.menu.visible = false;
        h.pad.scheme = "simple".into();
        let mut c = Ctx { h: &mut h, sim: &mut sim, cam: &mut cam };
        c.sim.m.start_pickup(false);
        c.h.push_pad_button(0, jb::RIGHT_STICK, true);
        c.h.drive(&mut c.sim.m);
        assert!(c.h.menu_q.is_empty(), "nothing reached the menu queue");
        assert_eq!(c.h.pad.last_action, "replay", "R3 on the simple set: the replay (no call open)");
        ui.pump(&mut c);
        assert!(ui.layer.seats.iter().all(|s| s.d.grid.is_none()), "no grid opened");
        assert!(rings(&ui, &c).is_empty() && hint(&ui, &c).is_none(), "nothing drawn, no hint");
    }

    fn begin_with_a(ui: &mut Ui, c: &mut Ctx) {
        use crate::bindings::PadEvent;
        assert!(ui.calib.as_ref().is_some_and(|k| k.intro), "the first screen is up");
        crate::ui::calib::tick(ui, c, crate::ui::calib::QUIET + 0.1);
        for pressed in [true, false] {
            c.h.dev_mut(0).raw.buttons[0] = pressed;
            crate::ui::calib::input(ui, c, MenuEv::Raw(PadEvent::Button { device: 0, index: 0, pressed }));
        }
        assert!(ui.calib.as_ref().is_some_and(|k| !k.intro), "A began the calibration");
    }

    #[test]
    fn calibration_opens_on_a_first_screen_that_binds_nothing() {
        use crate::bindings::PadEvent;
        use crate::ui::calib;
        let fresh = || {
            let (mut ui, mut h, sim, cam) = world();
            h.devices.push(crate::input::Dev { id: 0, name: "Xbox 360 Controller".into(), raw: Default::default(), entity: None });
            ui.menu.visible = false;
            ui.size = Vec2::new(1600.0, 900.0);
            (ui, h, sim, cam)
        };
        let press = |ui: &mut Ui, c: &mut Ctx, index: i64, pressed: bool| {
            c.h.dev_mut(0).raw.buttons[index as usize] = pressed;
            calib::input(ui, c, MenuEv::Raw(PadEvent::Button { device: 0, index, pressed }));
        };
        use crate::ui::{KEY_ENTER, KEY_ESCAPE, KEY_SPACE};
        let key = |code: i64| MenuEv::Key { code, ctrl: false, shift: false, alt: false };
        let bound = |c: &Ctx| c.h.bind1.to_json();
        let (mut ui, mut h, mut sim, mut cam) = fresh();
        let mut c = Ctx { h: &mut h, sim: &mut sim, cam: &mut cam };
        let before = bound(&c);
        c.h.dev_mut(0).raw.buttons[jb::Y as usize] = true;
        calib::start(&mut ui, &mut c, true);
        assert!(ui.calib.as_ref().unwrap().intro, "the first screen comes first");
        let mut cv = crate::ui::canvas::Canvas::new(Vec2::new(1600.0, 900.0));
        calib::draw(&ui, &c, &mut cv);
        let shown = cv.items.iter().filter_map(|it| if let crate::ui::canvas::Item::Text { s, .. } = it { Some(s.clone()) } else { None }).collect::<Vec<_>>();
        assert!(shown.iter().any(|s| s == calib::intro(c.h.hint_kind())), "{shown:?}");
        assert!(shown.iter().any(|s| s == "Begin"), "{shown:?}");
        assert!(!shown.iter().any(|s| s.contains("TOP face button")), "no control is asked for yet: {shown:?}");
        calib::input(&mut ui, &mut c, key(KEY_SPACE));
        press(&mut ui, &mut c, jb::A, true);
        press(&mut ui, &mut c, jb::A, false);
        assert!(ui.calib.as_ref().unwrap().intro, "nothing in the first half second begins it");
        calib::tick(&mut ui, &mut c, 1.0);
        press(&mut ui, &mut c, jb::A, true);
        press(&mut ui, &mut c, jb::A, false);
        assert!(ui.calib.as_ref().unwrap().intro, "A does not begin while a button held from before is down");
        for b in [jb::B, jb::X, jb::DPAD_UP] {
            press(&mut ui, &mut c, b, true);
            press(&mut ui, &mut c, b, false);
        }
        press(&mut ui, &mut c, jb::Y, false);
        assert_eq!(bound(&c), before, "nothing pressed on the first screen is bound");
        calib::tick(&mut ui, &mut c, 0.1);
        press(&mut ui, &mut c, jb::A, true);
        assert!(!ui.calib.as_ref().unwrap().intro, "all let go: A begins");
        press(&mut ui, &mut c, jb::A, false);
        calib::tick(&mut ui, &mut c, 0.5);
        press(&mut ui, &mut c, jb::Y, true);
        press(&mut ui, &mut c, jb::Y, false);
        assert_eq!(c.h.bind1.describe("y"), "button 3", "the next press is the first control's");
        for code in [KEY_SPACE, KEY_ENTER] {
            let (mut ui, mut h, mut sim, mut cam) = fresh();
            let mut c = Ctx { h: &mut h, sim: &mut sim, cam: &mut cam };
            calib::start(&mut ui, &mut c, true);
            calib::tick(&mut ui, &mut c, calib::QUIET + 0.1);
            calib::input(&mut ui, &mut c, key(code));
            assert!(!ui.calib.as_ref().unwrap().intro, "key {code} begins");
        }
        let (mut ui, mut h, mut sim, mut cam) = fresh();
        let mut c = Ctx { h: &mut h, sim: &mut sim, cam: &mut cam };
        calib::start(&mut ui, &mut c, true);
        calib::tick(&mut ui, &mut c, calib::QUIET + 0.1);
        let (bx, by, bw, bh) = calib::begin_button(ui.size);
        calib::input(&mut ui, &mut c, MenuEv::Click { x: bx - 30.0, y: by + bh * 0.5, right: false });
        assert!(ui.calib.as_ref().unwrap().intro, "a click beside Begin");
        calib::input(&mut ui, &mut c, MenuEv::Click { x: bx + bw * 0.5, y: by + bh * 0.5, right: false });
        assert!(!ui.calib.as_ref().unwrap().intro, "a click on Begin begins");
        let (mut ui, mut h, mut sim, mut cam) = fresh();
        let mut c = Ctx { h: &mut h, sim: &mut sim, cam: &mut cam };
        let before = bound(&c);
        calib::start(&mut ui, &mut c, true);
        calib::input(&mut ui, &mut c, key(KEY_ESCAPE));
        assert!(ui.calib.is_none(), "Esc skips");
        assert_eq!(bound(&c), before);
        assert!(c.h.s.calibrated.contains("Xbox 360 Controller;"), "not asked again at the next start");
    }

    #[test]
    fn the_completed_calibration_can_be_restarted_by_keyboard_mouse_and_pad() {
        use crate::bindings::PadEvent;
        use crate::ui::calib;
        use crate::ui::{KEY_DOWN, KEY_ENTER, KEY_ESCAPE};
        let (mut ui, mut h, mut sim, mut cam) = world();
        h.devices.push(crate::input::Dev { id: 0, name: "Xbox 360 Controller".into(), raw: Default::default(), entity: None });
        ui.menu.visible = false;
        ui.size = Vec2::new(1600.0, 900.0);
        let mut c = Ctx { h: &mut h, sim: &mut sim, cam: &mut cam };
        let key = |code: i64| MenuEv::Key { code, ctrl: false, shift: false, alt: false };
        let before = c.h.bind1.to_json();
        let press = |ui: &mut Ui, c: &mut Ctx, index: i64, pressed: bool| {
            c.h.dev_mut(0).raw.buttons[index as usize] = pressed;
            calib::input(ui, c, MenuEv::Raw(PadEvent::Button { device: 0, index, pressed }));
        };
        let run = |ui: &mut Ui, c: &mut Ctx| {
            begin_with_a(ui, c);
            calib::tick(ui, c, 0.5);
            press(ui, c, 7, true);
            press(ui, c, 7, false);
            assert_eq!(c.h.bind1.describe("y"), "button 7");
            for _ in 1..calib::STEPS.len() {
                calib::input(ui, c, key(KEY_ENTER));
            }
            calib::input(ui, c, key(KEY_ENTER));
            assert!(ui.calib.as_ref().is_some_and(|k| k.finish.is_some()), "the completion screen");
        };
        let restarted = |ui: &Ui, c: &Ctx| {
            let k = ui.calib.as_ref().expect("still calibrating");
            assert!(k.intro && k.finish.is_none(), "the pad's first screen again");
            assert_ne!(c.h.bind1.describe("y"), "button 7", "the run's results are gone");
        };
        calib::start(&mut ui, &mut c, true);
        run(&mut ui, &mut c);
        let mut cv = crate::ui::canvas::Canvas::new(Vec2::new(1600.0, 900.0));
        calib::draw(&ui, &c, &mut cv);
        let shown = cv.items.iter().filter_map(|it| if let crate::ui::canvas::Item::Text { s, .. } = it { Some(s.clone()) } else { None }).collect::<Vec<_>>();
        for w in ["Keep these controls", "Restart calibration", "Cancel"] {
            assert!(shown.iter().any(|s| s == w), "{w}: {shown:?}");
        }
        calib::input(&mut ui, &mut c, key(KEY_DOWN));
        calib::input(&mut ui, &mut c, key(KEY_ENTER));
        restarted(&ui, &c);
        run(&mut ui, &mut c);
        let (bx, by, bw, bh) = calib::choice_buttons(ui.size)[1];
        calib::input(&mut ui, &mut c, MenuEv::Click { x: bx + bw * 0.5, y: by + bh * 0.5, right: false });
        restarted(&ui, &c);
        run(&mut ui, &mut c);
        calib::tick(&mut ui, &mut c, 0.02);
        c.h.dev_mut(0).raw.axes[1] = 0.9;
        calib::tick(&mut ui, &mut c, 0.02);
        assert_eq!(ui.calib.as_ref().unwrap().finish.as_ref().unwrap().focused(), iq_pad::calib::Choice::Restart);
        c.h.dev_mut(0).raw.axes[1] = 0.0;
        calib::tick(&mut ui, &mut c, 0.02);
        press(&mut ui, &mut c, 0, true);
        press(&mut ui, &mut c, 0, false);
        restarted(&ui, &c);
        calib::input(&mut ui, &mut c, key(KEY_ESCAPE));
        assert!(ui.calib.is_none());
        assert_eq!(c.h.bind1.to_json(), before, "cancelled after a restart: the old calibration");
        ui.pad_test = None;
        calib::start(&mut ui, &mut c, true);
        run(&mut ui, &mut c);
        calib::input(&mut ui, &mut c, key(KEY_ESCAPE));
        assert!(ui.calib.is_none());
        assert_eq!(c.h.bind1.to_json(), before, "Cancel: the old calibration");
    }

    #[test]
    fn a_trigger_or_stick_still_held_into_the_next_step_does_not_bind_it() {
        use crate::bindings::{ja, Bind, PadEvent};
        let (mut ui, mut h, mut sim, mut cam) = world();
        h.keyboard = false;
        h.devices.push(crate::input::Dev { id: 0, name: "Xbox 360 Controller".into(), raw: Default::default(), entity: None });
        ui.menu.visible = false;
        let mut c = Ctx { h: &mut h, sim: &mut sim, cam: &mut cam };
        crate::ui::calib::start(&mut ui, &mut c, true);
        begin_with_a(&mut ui, &mut c);
        let feed = |ui: &mut Ui, c: &mut Ctx, pe: PadEvent| {
            match pe {
                PadEvent::Button { index, pressed, .. } => c.h.dev_mut(0).raw.buttons[index as usize] = pressed,
                PadEvent::Motion { axis, value, .. } => c.h.dev_mut(0).raw.axes[axis as usize] = value as f32,
            }
            crate::ui::calib::input(ui, c, MenuEv::Raw(pe));
        };
        let btn = |ui: &mut Ui, c: &mut Ctx, b: i64| {
            feed(ui, c, PadEvent::Button { device: 0, index: b, pressed: true });
            feed(ui, c, PadEvent::Button { device: 0, index: b, pressed: false });
        };
        let mv = |ui: &mut Ui, c: &mut Ctx, axis: i64, value: f64| feed(ui, c, PadEvent::Motion { device: 0, axis, value });
        let gap = |ui: &mut Ui, c: &mut Ctx| crate::ui::calib::tick(ui, c, 0.5);
        for (i, b) in [jb::Y, jb::B, jb::X, jb::A, jb::DPAD_UP, jb::DPAD_DOWN, jb::DPAD_LEFT, jb::DPAD_RIGHT, jb::LEFT_SHOULDER, jb::RIGHT_SHOULDER].into_iter().enumerate() {
            assert!(!["lt", "rt"].contains(&crate::ui::calib::STEPS[i].0));
            gap(&mut ui, &mut c);
            btn(&mut ui, &mut c, b);
        }
        assert_eq!(crate::ui::calib::STEPS[10].0, "lt");
        gap(&mut ui, &mut c);
        mv(&mut ui, &mut c, ja::TRIGGER_LEFT, 0.7);
        mv(&mut ui, &mut c, ja::TRIGGER_LEFT, 1.0);
        gap(&mut ui, &mut c);
        mv(&mut ui, &mut c, ja::TRIGGER_LEFT, 0.3);
        mv(&mut ui, &mut c, ja::TRIGGER_LEFT, 0.0);
        mv(&mut ui, &mut c, ja::TRIGGER_RIGHT, 1.0);
        mv(&mut ui, &mut c, ja::TRIGGER_RIGHT, 0.0);
        for b in [jb::BACK, jb::START, jb::GUIDE, jb::LEFT_STICK, jb::RIGHT_STICK] {
            gap(&mut ui, &mut c);
            btn(&mut ui, &mut c, b);
        }
        gap(&mut ui, &mut c);
        mv(&mut ui, &mut c, ja::LEFT_X, 1.0);
        mv(&mut ui, &mut c, ja::LEFT_X, 0.0);
        mv(&mut ui, &mut c, ja::LEFT_Y, 1.0);
        gap(&mut ui, &mut c);
        mv(&mut ui, &mut c, ja::LEFT_Y, 0.0);
        mv(&mut ui, &mut c, ja::RIGHT_X, 1.0);
        mv(&mut ui, &mut c, ja::RIGHT_X, 0.0);
        mv(&mut ui, &mut c, ja::RIGHT_Y, 1.0);
        mv(&mut ui, &mut c, ja::RIGHT_Y, 0.0);
        let b = &c.h.bind1;
        assert_eq!(b.map["lt"], Bind::Axis { axis: ja::TRIGGER_LEFT, sign: 1 });
        assert_eq!(b.map["rt"], Bind::Axis { axis: ja::TRIGGER_RIGHT, sign: 1 }, "RT: its own axis, not LT's let-go");
        assert_eq!(b.map["ls"], Bind::Stick { x: ja::LEFT_X, sx: 1, y: ja::LEFT_Y, sy: 1 });
        assert_eq!(b.map["rs"], Bind::Stick { x: ja::RIGHT_X, sx: 1, y: ja::RIGHT_Y, sy: 1 }, "the right stick: its own axes");
    }

    #[test]
    fn calibration_binds_the_dpad_shows_it_in_the_pad_test_and_the_dpad_throws() {
        use crate::bindings::{ja, PadEvent};
        let (mut ui, mut h, mut sim, mut cam) = world();
        h.keyboard = false;
        h.pause_throw = false;
        h.devices.push(crate::input::Dev { id: 0, name: "Xbox 360 Controller".into(), raw: Default::default(), entity: None });
        ui.menu.visible = false;
        h.pad.scheme = "simple".into();
        h.pad.show_path = false;
        let mut c = Ctx { h: &mut h, sim: &mut sim, cam: &mut cam };
        assert_eq!(c.h.pad_device(), 0);
        crate::ui::calib::start(&mut ui, &mut c, true);
        assert!(ui.calib.is_some());
        begin_with_a(&mut ui, &mut c);
        let x360: [(&str, &[(Option<i64>, i64)]); 19] = [
            ("y", &[(None, jb::Y)]), ("b", &[(None, jb::B)]), ("x", &[(None, jb::X)]), ("a", &[(None, jb::A)]),
            ("up", &[(None, jb::DPAD_UP)]), ("down", &[(None, jb::DPAD_DOWN)]), ("left", &[(None, jb::DPAD_LEFT)]), ("right", &[(None, jb::DPAD_RIGHT)]),
            ("lb", &[(None, jb::LEFT_SHOULDER)]), ("rb", &[(None, jb::RIGHT_SHOULDER)]),
            ("lt", &[(Some(ja::TRIGGER_LEFT), 0)]), ("rt", &[(Some(ja::TRIGGER_RIGHT), 0)]),
            ("back", &[(None, jb::BACK)]), ("start", &[(None, jb::START)]), ("guide", &[(None, jb::GUIDE)]),
            ("l3", &[(None, jb::LEFT_STICK)]), ("r3", &[(None, jb::RIGHT_STICK)]),
            ("ls", &[(Some(ja::LEFT_X), 0), (Some(ja::LEFT_Y), 0)]), ("rs", &[(Some(ja::RIGHT_X), 0), (Some(ja::RIGHT_Y), 0)]),
        ];
        let feed = |ui: &mut Ui, c: &mut Ctx, pe: PadEvent| {
            match pe {
                PadEvent::Button { index, pressed, .. } => c.h.dev_mut(0).raw.buttons[index as usize] = pressed,
                PadEvent::Motion { axis, value, .. } => c.h.dev_mut(0).raw.axes[axis as usize] = value as f32,
            }
            crate::ui::calib::input(ui, c, MenuEv::Raw(pe));
        };
        for (i, (id, sends)) in x360.iter().enumerate() {
            assert_eq!(crate::ui::calib::STEPS[i].0, *id);
            crate::ui::calib::tick(&mut ui, &mut c, 0.5);
            for (axis, b) in sends.iter() {
                match axis {
                    None => {
                        feed(&mut ui, &mut c, PadEvent::Button { device: 0, index: *b, pressed: true });
                        feed(&mut ui, &mut c, PadEvent::Button { device: 0, index: *b, pressed: false });
                    }
                    Some(a) => {
                        feed(&mut ui, &mut c, PadEvent::Motion { device: 0, axis: *a, value: 1.0 });
                        feed(&mut ui, &mut c, PadEvent::Motion { device: 0, axis: *a, value: 0.0 });
                    }
                }
            }
        }
        let mut cv = crate::ui::canvas::Canvas::new(Vec2::new(1600.0, 900.0));
        crate::ui::calib::draw(&ui, &c, &mut cv);
        let shown = cv.items.iter().filter_map(|it| if let crate::ui::canvas::Item::Text { s, .. } = it { Some(s.clone()) } else { None }).collect::<Vec<_>>().join("\n");
        for (dir, n) in [("UP", 11), ("DOWN", 12), ("LEFT", 13), ("RIGHT", 14)] {
            assert!(shown.contains(&format!("D-pad {dir}      button {n}")), "the screen shows D-pad {dir}: button {n}:\n{shown}");
        }
        crate::ui::calib::tick(&mut ui, &mut c, 0.5);
        feed(&mut ui, &mut c, PadEvent::Button { device: 0, index: jb::A, pressed: true });
        feed(&mut ui, &mut c, PadEvent::Button { device: 0, index: jb::A, pressed: false });
        assert!(ui.calib.as_ref().is_some_and(|k| k.finish.is_some()), "the completion screen");
        crate::ui::calib::input(&mut ui, &mut c, MenuEv::Key { code: crate::ui::KEY_ENTER, ctrl: false, shift: false, alt: false });
        assert!(ui.calib.is_none(), "the calibration ended");
        assert!(c.h.s.calibrated.contains("Xbox 360 Controller;"));
        let po: serde_json::Value = serde_json::from_str(
            r#"{"a":{"button":0},"b":{"button":1},"back":{"button":4},"down":{"button":12},"guide":{"button":5},"l3":{"button":7},
            "lb":{"button":9},"left":{"button":13},"ls":{"x":0,"sx":1,"y":1,"sy":1},"lt":{"axis":4,"sign":1},"r3":{"button":8},
            "rb":{"button":10},"right":{"button":14},"rs":{"x":2,"sx":1,"y":3,"sy":1},"rt":{"axis":5,"sign":1},"start":{"button":6},
            "up":{"button":11},"x":{"button":2},"y":{"button":3}}"#,
        )
        .unwrap();
        let ours: serde_json::Value = serde_json::from_str(&c.h.bind1.to_json()).unwrap();
        assert_eq!(ours, po, "the calibration saved what the PO's did");
        assert!(ui.pad_test.is_some(), "after the calibration from Settings: the gamepad test");
        for (b, dir, what) in [(jb::DPAD_UP, "up", "hammer"), (jb::DPAD_LEFT, "left", "backhand"), (jb::DPAD_RIGHT, "right", "forehand"), (jb::DPAD_DOWN, "down", "dump")] {
            c.h.dev_mut(0).raw.buttons[b as usize] = true;
            let mut cv = crate::ui::canvas::Canvas::new(Vec2::new(1600.0, 900.0));
            crate::ui::padtest::draw(&mut ui, &mut c, &mut cv);
            let last = ui.pad_test.as_ref().unwrap().last.clone();
            assert!(last.starts_with(&format!("D-pad {dir}")) && last.contains(what), "the pad test shows D-pad {dir}: {last:?}");
            c.h.dev_mut(0).raw.buttons[b as usize] = false;
        }
        crate::ui::padtest::input(&mut ui, &mut c, MenuEv::Btn { dev: 0, index: jb::B });
        assert!(ui.pad_test.is_none());
        c.h.pad.paused = false;
        ui.menu.visible = false;
        c.h.menu_up = false;
        for (b, kind) in [(jb::DPAD_UP, "hammer"), (jb::DPAD_LEFT, "backhand"), (jb::DPAD_RIGHT, "forehand")] {
            c.sim.m.start_practice("throw", 1);
            ui.pump(&mut c);
            for _ in 0..600 {
                c.h.drive(&mut c.sim.m);
                if c.h.pad.aiming {
                    break;
                }
                c.sim.m.step(vu_sim::match_::DT);
            }
            assert!(c.h.pad.aiming, "the practice's thrower aims");
            let before = c.sim.m.windups;
            c.h.push_pad_button(0, b, true);
            c.h.drive(&mut c.sim.m);
            c.h.push_pad_button(0, b, false);
            c.h.drive(&mut c.sim.m);
            assert_eq!(c.sim.m.windups, before + 1, "D-pad {kind} throws after the calibration (action {:?})", c.h.pad.last_action);
            assert!(c.sim.m.windup_kind.contains(kind) || c.sim.m.windup_kind == vu_sim::throw_solver::UDBH, "{kind}: {}", c.sim.m.windup_kind);
        }
    }

    #[test]
    fn in_throw_practice_l3_is_the_preview_r3_the_throwing_and_neither_opens_the_grid() {
        let (mut ui, mut h, mut sim, mut cam) = world();
        h.keyboard = false;
        ui.menu.visible = false;
        h.pad.scheme = "simple".into();
        let mut c = Ctx { h: &mut h, sim: &mut sim, cam: &mut cam };
        c.sim.m.start_practice("throw", 1);
        assert!(c.sim.m.tp_basket(), "level 1 has the basket");
        ui.pump(&mut c);
        assert!(!ui.modal() && !c.h.menu_up && !c.h.dialog_up && kind(&ui, &c) == Kind::None, "live play: no screen up");
        let no_grid = |ui: &Ui, c: &Ctx| ui.layer.seats.iter().all(|s| s.d.grid.is_none()) && rings(ui, c).is_empty() && hint(ui, c).is_none();
        c.h.push_pad_button(0, jb::LEFT_STICK, true);
        c.h.drive(&mut c.sim.m);
        assert!(c.h.menu_q.is_empty(), "L3 did not reach the menu queue");
        assert_eq!(c.h.pad.last_action, "preview", "L3: the throw preview");
        assert!(c.sim.m.tp_preview);
        ui.pump(&mut c);
        assert!(no_grid(&ui, &c), "L3 opened no grid");
        c.h.push_pad_button(0, jb::LEFT_STICK, false);
        c.h.push_pad_button(0, jb::RIGHT_STICK, true);
        c.h.drive(&mut c.sim.m);
        assert!(c.h.menu_q.is_empty(), "R3 did not reach the menu queue");
        assert_eq!(c.h.pad.last_action, "throwing", "R3: back to throwing");
        assert!(!c.sim.m.tp_preview);
        ui.pump(&mut c);
        assert!(no_grid(&ui, &c), "R3 opened no grid");
        c.h.push_pad_button(0, jb::RIGHT_STICK, false);
        c.h.drive(&mut c.sim.m);
        ui.replay.playing = true;
        c.h.menu_up = ui.modal();
        assert!(c.h.menu_up);
        c.h.push_pad_button(0, jb::RIGHT_STICK, true);
        c.h.drive(&mut c.sim.m);
        let evs = std::mem::take(&mut c.h.menu_q);
        assert!(!evs.is_empty(), "the replay screen takes the press");
        for ev in &evs {
            assert!(!route(&mut ui, &mut c, ev), "the pad layer leaves {ev:?} to the replay");
        }
        assert!(no_grid(&ui, &c), "R3 in the replay opened no grid");
    }

    fn assert_all_reachable(ui: &Ui, kind: Kind, what: &str) {
        let pts = points(ui, kind);
        assert!(!pts.is_empty(), "{what}: no points");
        let bad = iq_pad::grid::unreachable(&pts, window_of(ui));
        assert!(bad.is_empty(), "{what}: not reachable: {bad:?}");
    }

    #[test]
    fn every_mouse_clickable_element_of_the_main_menu_and_settings_is_reachable_through_the_grid() {
        let (mut ui, mut h, mut sim, mut cam) = world();
        let mut c = Ctx { h: &mut h, sim: &mut sim, cam: &mut cam };
        ui.open_menu(&mut c);
        let size = Vec2::new(window_of(&ui).w as f32, window_of(&ui).h as f32);
        let label_list = |l: &[(&str, &str)]| l.iter().map(|(_, t)| t.to_string()).collect::<Vec<_>>();
        let heads = ["Play", "Game", "Settings", "Help"];
        for (page, expect) in [("main", label_list(menu::MAIN)), ("settings", label_list(menu::SETTINGS)), ("help", label_list(menu::HELP))] {
            match page {
                "main" => ui.menu.show_main(),
                "settings" => ui.menu.show_settings(0),
                _ => ui.menu.show_help_page(),
            }
            let pts = points(&ui, Kind::Menu);
            for (i, (x, y, w, hh)) in crate::ui::mouse::row_rects(&ui, size) {
                assert_eq!(crate::ui::mouse::row_at(&ui, x + w * 0.5, y + hh * 0.5), Some(i), "{page}: the mouse answers for row {i}");
                assert!(pts.iter().any(|p| p.id == format!("row:{i}")), "{page}: row {i} is a point");
            }
            let mut seen: Vec<String> = vec![];
            for sel in 0..ui.menu.items.len() {
                ui.menu.selected = sel;
                for p in points(&ui, Kind::Menu) {
                    seen.push(p.label.clone());
                }
            }
            for l in expect.iter() {
                assert!(seen.contains(l), "{page}: '{l}' can never be reached; points seen: {seen:?}");
            }
            for hd in heads {
                assert!(pts.iter().any(|p| p.label == hd), "{page}: heading {hd} is a point");
            }
            for sel in [0, ui.menu.items.len() / 2, ui.menu.items.len() - 1] {
                ui.menu.selected = sel;
                assert_all_reachable(&ui, Kind::Menu, page);
            }
        }
    }

    fn with_dialog(ui: &mut Ui, c: &mut Ctx) {
        c.sim.m.pr_hold = true;
        c.sim.m.start_practice("swings", 1);
        ui.menu.visible = false;
        ui.dialog_tick(c);
        assert!(ui.dialog_up, "the practice dialog is up");
    }

    #[test]
    fn the_practice_dialogs_rows_are_reachable_and_the_grid_clicks_them() {
        let (mut ui, mut h, mut sim, mut cam) = world();
        let mut c = Ctx { h: &mut h, sim: &mut sim, cam: &mut cam };
        with_dialog(&mut ui, &mut c);
        assert_eq!(kind(&ui, &c), Kind::Dialog);
        let pts = points(&ui, Kind::Dialog);
        let labels: Vec<&str> = pts.iter().map(|p| p.label.as_str()).collect();
        assert_eq!(labels, ["Instant replay", "Next play", "Next practice", "Speed", "Wind", "Offence / defence"]);
        let rows = crate::ui::screens::dialog_rows(&ui, &mut c);
        for (r, p) in rows.iter().zip(&pts) {
            assert!(r.0.starts_with(&p.label), "the dialog's own row '{}' is the point '{}'", r.0, p.label);
        }
        assert_all_reachable(&ui, Kind::Dialog, "the practice dialog");
        let wind = c.sim.m.pr_wind_kind.clone();
        let w = window_of(&ui);
        assert!(r3(&mut ui, &mut c));
        let cell = cell_holding(&pts, w, "dlg:4");
        point_at(&mut ui, &mut c, cell);
        step_to_and_click(&mut ui, &mut c, Kind::Dialog, "dlg:4");
        assert_ne!(c.sim.m.pr_wind_kind, wind, "A on the Wind point stepped the wind");
        assert_eq!(ui.dlg_sel, 4);
        assert!(grid_of(&ui).is_none());
    }

    #[test]
    fn the_dialog_takes_r3_and_the_dpad_but_never_the_stick_from_the_pads_events() {
        let (mut ui, mut h, mut sim, mut cam) = world();
        h.keyboard = false;
        let mut c = Ctx { h: &mut h, sim: &mut sim, cam: &mut cam };
        with_dialog(&mut ui, &mut c);
        c.h.push_pad_button(0, jb::RIGHT_STICK, true);
        c.h.drive(&mut c.sim.m);
        ui.pump(&mut c);
        assert!(grid_of(&ui).is_some(), "R3 in the dialog opened the grid");
        c.h.push_pad_axis(0, crate::bindings::ja::LEFT_X, 1.0);
        c.h.push_pad_axis(0, crate::bindings::ja::LEFT_Y, -1.0);
        c.h.drive(&mut c.sim.m);
        ui.pump(&mut c);
        assert_eq!(grid_of(&ui).unwrap().cell, 5, "the stick up and right moves nothing");
        c.h.push_pad_axis(0, crate::bindings::ja::LEFT_X, 0.0);
        c.h.push_pad_axis(0, crate::bindings::ja::LEFT_Y, 0.0);
        c.h.drive(&mut c.sim.m);
        ui.pump(&mut c);
        assert_eq!(grid_of(&ui).unwrap().cell, 5, "nor does its release");
        c.h.push_pad_button(0, jb::DPAD_UP, true);
        c.h.drive(&mut c.sim.m);
        ui.pump(&mut c);
        c.h.push_pad_button(0, jb::DPAD_UP, false);
        c.h.drive(&mut c.sim.m);
        ui.pump(&mut c);
        assert_eq!(grid_of(&ui).unwrap().cell, 8, "the D-pad moves the highlight");
    }

    #[test]
    fn y_goes_to_the_analysis_screen_and_back() {
        let (mut ui, mut h, mut sim, mut cam) = world();
        let mut c = Ctx { h: &mut h, sim: &mut sim, cam: &mut cam };
        c.sim.m.start_pickup(false);
        ui.open_menu(&mut c);
        ui.menu.show_main();
        press_btn(&mut ui, &mut c, jb::Y);
        let there = ui.analysis.is_some();
        if there {
            press_btn(&mut ui, &mut c, jb::Y);
            assert!(ui.analysis.is_none() && ui.menu.visible, "Y again: back to the menu");
        } else {
            assert!(ui.menu.visible, "no analysis possible here: the menu stays");
        }
    }

    #[test]
    fn ask_the_ai_is_reached_by_the_dpad_and_by_the_grid() {
        let (mut ui, mut h, mut sim, mut cam) = world();
        let mut c = Ctx { h: &mut h, sim: &mut sim, cam: &mut cam };
        let mut cfg = iq_llm::Config::default().with_backend(iq_llm::Backend::Online);
        cfg.online_url = "http://127.0.0.1:9".into();
        ui.ai.config = Some(cfg);
        ui.ai.cache = Some(None);
        ui.ai.book = Some(None);
        ui.analysis = Some(crate::ui::analysis::Analysis { info: crate::ui::ai::tests::sample_info(), selected: 0, pick: 0, ai: None });
        assert_eq!(kind(&ui, &c), Kind::Analysis);
        assert!(press_btn(&mut ui, &mut c, jb::DPAD_RIGHT));
        assert!(ui.analysis.as_ref().unwrap().ai.is_some(), "D-pad right asked the AI");
        assert!(press_btn(&mut ui, &mut c, jb::DPAD_RIGHT));
        assert!(ui.analysis.as_ref().unwrap().ai.is_none(), "D-pad right again: cancelled or put away");
        let pts = points(&ui, Kind::Analysis);
        assert!(pts.iter().any(|p| p.id == "ask" && p.label == "Ask the AI"));
        assert_all_reachable(&ui, Kind::Analysis, "the analysis screen");
        assert!(r3(&mut ui, &mut c));
        let cell = cell_holding(&pts, window_of(&ui), "ask");
        point_at(&mut ui, &mut c, cell);
        step_to_and_click(&mut ui, &mut c, Kind::Analysis, "ask");
        assert!(ui.analysis.as_ref().unwrap().ai.is_some(), "the grid's Ask the AI asked");
        assert!(ui.analysis.is_some(), "the screen stays");
    }

    #[test]
    fn a_seats_monitor_and_sound_come_from_the_plan() {
        use iq_sgwplay::seats::{Plan, Seat};
        let mut a = Seat::with(0, "here", "keyboard", 1);
        a.sound = "alsa_output.speakers".into();
        let mut b = Seat::with(1, "here", "gilrs:0", 0);
        b.sound = "alsa_output.headset".into();
        let net = Seat::with(2, "net", "", 3);
        let mut plan = Plan::new("ultimate", "local", vec![a, b, net]);
        let p = seat_places(&plan);
        assert_eq!(p, vec![SeatPlace { screen: 1, sound: "alsa_output.speakers".into() }, SeatPlace { screen: 0, sound: "alsa_output.headset".into() }]);
        plan.share_screen = true;
        assert!(seat_places(&plan).iter().all(|s| s.screen == 1), "a shared screen: every seat on the first seat's monitor");
        let lobby = vec![
            iq_sgwplay::screens::Monitor { name: "DP-1".into(), w: 1920, h: 1080, x: 1920, y: 0, primary: true },
            iq_sgwplay::screens::Monitor { name: "HDMI-1".into(), w: 1920, h: 1080, x: 0, y: 0, primary: false },
        ];
        let cands: Vec<Candidate> = vec![("HDMI-A-1".into(), 0, 0), ("DP-1".into(), 1920, 0)];
        assert_eq!(pick_monitor(&lobby, 0, &cands), Some(1));
        assert_eq!(pick_monitor(&lobby, 1, &cands), Some(0));
        assert_eq!(pick_monitor(&[], 1, &cands), Some(1), "no lobby list: left to right");
    }

    fn po_plan() -> iq_sgwplay::seats::Plan {
        use iq_sgwplay::seats::{Plan, Seat};
        let mut a = Seat::with(0, "here", "keyboard", 0);
        a.name = "light".into();
        let mut b = Seat::with(1, "here", "gilrs:0", 1);
        b.name = "dark".into();
        Plan::new("ultimate", "local", vec![a, b])
    }

    #[test]
    fn a_two_seat_plan_asks_for_a_window_each_or_one_shared() {
        let mut plan = po_plan();
        assert_eq!(plan_windows(Some(&plan)), Some(2), "own monitors: a window each");
        assert_eq!(seat_places(&plan).iter().map(|p| p.screen).collect::<Vec<_>>(), vec![0, 1], "seat 0 on monitor 1, seat 1 on monitor 2");
        assert_eq!(plan_seat_team(Some(&plan), 0), Some(0), "the game's own window: seat 0, the Light team");
        assert_eq!(plan_seat_team(Some(&plan), 1), Some(1), "the second view: seat 1, the Dark team");
        assert_eq!(plan_seat_name(Some(&plan), 1).as_deref(), Some("dark"));
        assert_eq!(plan_team_name(Some(&plan), 0).as_deref(), Some("light"));
        assert_eq!(plan_team_name(Some(&plan), 1).as_deref(), Some("dark"));
        assert_eq!(plan_seats_note(Some(&plan)).as_deref(), Some("light: keyboard and mouse    dark: gamepad"));
        plan.share_screen = true;
        assert_eq!(plan_windows(Some(&plan)), Some(1), "a shared screen: one window");
        plan.seats.truncate(1);
        assert_eq!(plan_windows(Some(&plan)), None, "one seat here: the settings decide");
        assert_eq!(plan_seats_note(Some(&plan)), None);
        assert_eq!(plan_windows(None), None);
        plan.seats[0].name = " ".into();
        assert_eq!(plan_team_name(Some(&plan), 0), None, "no name: the team's own");
    }
}
