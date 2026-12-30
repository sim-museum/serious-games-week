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

