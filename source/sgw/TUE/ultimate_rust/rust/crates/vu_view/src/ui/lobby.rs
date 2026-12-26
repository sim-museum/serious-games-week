// SPDX-License-Identifier: MPL-2.0

use super::canvas::{Align, Canvas};
use super::*;
use bevy::prelude::Color;
use iq_sgwplay::browser::Browser;
use iq_sgwplay::lobby::{LobbyModel, Outcome};
use iq_sgwplay::pads::PadInfo;
use iq_sgwplay::seats::{Plan, Rules};

#[derive(Default)]
pub struct Lobby {
    pub open: bool,
    pub done: bool,
    pub signed_in: bool,
    pub what: String,
    pub model: Option<LobbyModel>,
    pub field: Option<usize>,
    pub browser: Option<Browser>,
    pub found_n: usize,
    pub pads_n: usize,
    pub waiting: bool,
    pub room: Option<iq_lobby::Room>,
    pub password: String,
    pub calibrating: bool,
    pub after_calib: Option<bool>,
    pub back_pending: bool,
    pub added: Vec<vu_net::proto::HerePlayer>,
    pub added_devs: Vec<String>,
    pub monitors: Vec<String>,
    pub add_typing: bool,
    pub add_name: String,
    pub demo: Option<crate::netplay::NetStatus>,
    pub demo_pads: Vec<PadInfo>,
}

pub fn rules() -> Rules {
    let mut r = Rules::new("ultimate", "Ultimate", &["Player 1", "Player 2", "Player 3", "Player 4", "Player 5", "Player 6", "Player 7", "Player 8"], 47070);
    r.host_seat_fixed = true;
    r.max_here = 2;
    r.layout = "shared".into();
    iq_sgwplay::seats::require_names(r)
}

fn colours() -> Vec<(u8, u8, u8)> {
    vec![(0x4f, 0x8f, 0xe8), (0x8c, 0x1a, 0x26)]
}

pub fn wanted(ui: &Ui, c: &Ctx) -> bool {
    c.h.persist && !ui.lobby.signed_in
}

fn pad_list(c: &Ctx) -> Vec<PadInfo> {
    c.h.devices.iter().map(|d| PadInfo { path: format!("pad{}", d.id), name: d.name.clone() }).collect()
}

pub fn open(ui: &mut Ui, c: &mut Ctx, what: &str) {
    let name = {
        let u = menu::default_name();
        if !c.h.s.net_name.is_empty() { c.h.s.net_name.clone() } else if u.len() >= 3 { menu::capitalize(&u) } else { "Player 1".into() }
    };
    let pads = pad_list(c);
    let kinds: Vec<(String, iq_pad::kind::DeviceKind)> = c.h.devices.iter().map(|d| {
        let n = d.name.to_lowercase();
        (format!("pad{}", d.id), if crate::pad::NOT_PADS.iter().any(|w| n.contains(w)) { iq_pad::kind::DeviceKind::Other } else { iq_pad::kind::DeviceKind::Gamepad })
    }).collect();
    let mut m = LobbyModel::new(rules(), ui.plan.clone().map(dialog_plan), &name, pads.clone(), c.h.s.monitors.max(1)).with_colours(colours()).with_device_kinds(kinds);
    m.addresses = iq_sgwplay::browser::addresses();
    if !what.is_empty() {
        if ui.plan.as_ref().is_some_and(|p| p.mode == "local" && p.seats.iter().filter(|s| s.kind == "here").count() >= 2) {
            m.set_mode_key("local");
        } else {
            m = m.into_solo();
        }
    } else if !hosting(ui) {
        m = m.with_setup();
    }
    ui.lobby.model = Some(m);
    ui.lobby.what = what.to_string();
    ui.lobby.field = None;
    ui.lobby.pads_n = pads.len();
    if ui.lobby.browser.is_none() && c.h.persist {
        ui.lobby.browser = Some(Browser::new(Some("ultimate")));
    }
    ui.lobby.open = true;
    ui.lobby.waiting = false;
    ui.menu.visible = false;
    c.h.pad.paused = true;
}

pub fn open_net(ui: &mut Ui, c: &mut Ctx, mode: &str, address: &str) {
    open(ui, c, "");
    if let Some(m) = ui.lobby.model.as_mut() {
        m.set_mode_key(mode);
        if !address.is_empty() {
            m.set_address(address);
        }
    }
}

fn dialog_plan(mut p: Plan) -> Plan {
    for s in p.seats.iter_mut() {
        if let Some(n) = s.device.strip_prefix("gilrs:") {
            s.device = format!("pad{}", n.trim());
        }
    }
    p
}

pub fn joined(ui: &Ui) -> usize {
    ui.net.as_ref().filter(|n| n.role == Some(crate::netplay::NetRole::Host)).map_or(0, |n| n.players.iter().filter(|p| !p.host).count())
}

fn hosting(ui: &Ui) -> bool {
    ui.net.as_ref().is_some_and(|n| n.role == Some(crate::netplay::NetRole::Host))
}

fn draw_swatches(cv: &mut Canvas, v: &iq_sgwplay::lobby::LobbyView) {
    use bevy::prelude::Vec2;
    for (_, k, x, y, r, st) in swatches(v) {
        let (cr, cg, cb) = iq_sgwplay::seats::PLAYER_COLOURS[k].2;
        let c = col((cr, cg, cb));
        match st {
            'c' | 'a' => {
                cv.disc(Vec2::new(x, y), r + 3.5, Color::srgb(0.1, 0.1, 0.1));
                cv.disc(Vec2::new(x, y), r + 1.5, Color::WHITE);
                cv.disc(Vec2::new(x, y), r, c);
            }
            't' => {
                cv.disc(Vec2::new(x, y), r, Color::srgb(0.82, 0.82, 0.82));
                cv.disc(Vec2::new(x, y), r * 0.45, Color::srgba(cr as f32 / 255.0, cg as f32 / 255.0, cb as f32 / 255.0, 0.35));
            }
            _ => {
                cv.disc(Vec2::new(x, y), r + 1.0, Color::srgb(0.55, 0.55, 0.55));
                cv.disc(Vec2::new(x, y), r, c);
            }
        }
    }
}

pub fn open_waiting(ui: &mut Ui, c: &mut Ctx) {
    ui.lobby.open = true;
    ui.lobby.waiting = true;
    ui.lobby.field = None;
    ui.lobby.room = None;
    ui.menu.visible = false;
    c.h.pad.paused = true;
}

pub fn room_view(ui: &Ui) -> iq_lobby::RoomView {
    if let Some(r) = ui.lobby.room.as_ref() {
        return r.view();
    }
    let st = crate::netplay::NetStatus { role: Some(crate::netplay::NetRole::Host), ..Default::default() };
    let mut r = room::new_room(&st);
    r.status_line = Some("Starting the network game...".into());
    r.view()
}

pub fn start_match(ui: &mut Ui, c: &mut Ctx) {
    ui.lobby.open = false;
    ui.lobby.waiting = false;
    c.h.pad.paused = false;
    ui.lobby.done = true;
    if let Some(d) = ui.lobby.room.as_ref().and_then(|r| r.display.as_ref()).map(|p| p.display.clone()) {
        apply_display(ui, c, &d);
    }
    let what = crate::settings::net_game_or_default(&c.h.s.net_game);
    menu::choose(ui, c, &what);
    ui.lobby.done = false;
}

pub fn display_views() -> Vec<(String, String)> {
    vec![
        (String::new(), "the game's own view".into()),
        ("end".into(), "from the end zone".into()),
        ("upfield".into(), "looking upfield".into()),
        ("thrower".into(), "behind the thrower".into()),
        ("turn".into(), "turning with the play".into()),
    ]
}

pub fn apply_display(ui: &mut Ui, c: &mut Ctx, d: &iq_lobby::Display) {
    c.h.s.fullscreen = d.full;
    if (d.text - c.h.s.text_scale as f32).abs() > 1e-3 {
        let k = (d.text as f64 * 10.0).round().clamp(7.0, 20.0) / 10.0;
        c.h.s.text_scale = k;
        crate::canvas::set_text_scale(k);
    }
    if !d.view.is_empty() {
        menu::set_cam(c, &d.view);
    }
    ui.window_req = Some((d.full, d.size));
    ui.save_settings(c);
}

pub fn my_controller(c: &Ctx) -> iq_lobby::Controller {
    let d = c.h.pad_device();
    if d < 0 || c.h.controls_name() == "Keyboard and mouse" {
        return iq_lobby::Controller::Keyboard;
    }
    let name = c.h.dev_name(d);
    iq_lobby::Controller::device("gamepad", c.h.s.calibrated.split(';').any(|x| x == name))
}

pub fn start_game_line(c: &Ctx) -> String {
    let key = iq_pad::hints::hint(&room::TASK_NEXT, c.h.hint_kind());
    format!("Start Game begins {}   ({key}: another)", crate::settings::net_game_words(&c.h.s.net_game))
}

fn press_start(ui: &mut Ui, c: &mut Ctx) {
    let Some(r) = ui.lobby.room.as_mut() else { return };
    if r.display.as_ref().is_some_and(|p| p.open) {
        display_done(ui);
        return;
    }
    let going = if r.is_host { r.can_start() } else { r.connected && r.me.is_some() && !r.me_ready() };
    if going {
        let host = r.is_host;
        let pads = needs_calib(ui, c);
        if !pads.is_empty() {
            room_calib(ui, c, pads, Some(host));
            return;
        }
    }
    let Some(r) = ui.lobby.room.as_mut() else { return };
    if r.is_host {
        if r.start().is_ok() {
            start_match(ui, c);
        }
    } else {
        r.toggle_ready();
    }
}

fn leave_room(ui: &mut Ui, c: &mut Ctx) {
    if ui.net.as_ref().is_some_and(|n| n.role == Some(crate::netplay::NetRole::Join) && n.phase == crate::netplay::NetPhase::Failed && crate::netplay::unreachable_line(&n.line)) {
        ui.lobby.room = None;
        ui.lobby.waiting = false;
        ui.net_asks.push(NetAsk::Single);
        let a = c.h.s.net_address.clone();
        open_net(ui, c, "join", &a);
        if let Some(m) = ui.lobby.model.as_mut() {
            m.next();
        }
        return;
    }
    let how = ui.lobby.room.as_mut().map(|r| r.leave());
    forget_added(ui);
    ui.lobby.open = false;
    ui.lobby.waiting = false;
    c.h.pad.paused = false;
    match how {
        Some(iq_lobby::Leaving::LeaveTable) => ui.net_asks.push(NetAsk::Leave),
        _ => {
            ui.net_asks.push(NetAsk::Single);
            ui.open_menu(c);
            ui.menu.note = "You closed your table: this computer plays on its own again".into();
        }
    }
}

fn password_retry(ui: &mut Ui, c: &mut Ctx) {
    let pw = std::mem::take(&mut ui.lobby.password);
    if ui.lobby.room.as_mut().and_then(|r| r.password_retry()).is_none() {
        return;
    }
    ui.lobby.room = None;
    ui.lobby.open = false;
    ui.lobby.waiting = false;
    c.h.pad.paused = false;
    ui.net_asks.push(NetAsk::Retry(pw));
}

fn room_input(ui: &mut Ui, c: &mut Ctx, ev: MenuEv) {
    if ui.lobby.room.as_ref().is_some_and(|r| r.asking_password()) {
        match ev {
            MenuEv::Text(t) => {
                for ch in t.chars().filter(|ch| !ch.is_control()) {
                    if ui.lobby.password.chars().count() < iq_sgwplay::joinauth::MAX_LEN {
                        ui.lobby.password.push(ch);
                    }
                }
            }
            MenuEv::Key { code, .. } if code == KEY_BACKSPACE => {
                ui.lobby.password.pop();
            }
            MenuEv::Key { code, .. } if code == KEY_ENTER || code == KEY_KP_ENTER => password_retry(ui, c),
            MenuEv::Key { code, .. } if code == KEY_ESCAPE => leave_room(ui, c),
            MenuEv::Btn { index, .. } if index == jb::A || index == jb::START => password_retry(ui, c),
            MenuEv::Btn { index, .. } if index == jb::B => leave_room(ui, c),
            MenuEv::Click { x, y, right: false } => {
                let (dx, dy) = design_xy_in(ui, x, y, room::DESIGN);
                match room::button_at(&room_view(ui), dx, dy) {
                    Some(room::Button::Retry) => password_retry(ui, c),
                    Some(room::Button::Leave) => leave_room(ui, c),
                    _ => {}
                }
            }
            MenuEv::Click { right: true, .. } => leave_room(ui, c),
            _ => {}
        }
        return;
    }
    if display_input(ui, &ev) {
        return;
    }
    if add_input(ui, c, &ev) {
        return;
    }
    let host = ui.lobby.room.as_ref().is_some_and(|r| r.is_host);
    if let MenuEv::Click { x, y, right: false } = ev {
        let (dx, dy) = design_xy_in(ui, x, y, room::DESIGN);
        match room::button_at(&room_view(ui), dx, dy) {
            Some(room::Button::TaskNext) => return step_net_game(ui, c),
            Some(room::Button::TaskPrev) => return step_net_game_back(ui, c),
            Some(room::Button::Calibrate) => return calibrate_from_room(ui, c),
            Some(room::Button::CtlStep(d)) => return controller_step(ui, c, d),
            Some(room::Button::Display) => return display_open(ui),
            Some(room::Button::DispStep(i, d)) => {
                if let Some(p) = ui.lobby.room.as_mut().and_then(|r| r.display.as_mut()) {
                    p.at = i;
                    p.step(i, d);
                }
                return;
            }
            Some(room::Button::DispDone) => return display_done(ui),
            Some(room::Button::AddToggle) => return add_toggle(ui),
            Some(room::Button::AddStep(w, d)) => return add_step(ui, w, d),
            Some(room::Button::AddName) => {
                ui.lobby.add_typing = true;
                return;
            }
            Some(room::Button::AddConfirm) => return add_confirm(ui, c),
            _ => {}
        }
    }
    match ev {
        MenuEv::Key { code, .. } if code == KEY_C => calibrate_from_room(ui, c),
        MenuEv::Key { code, .. } if code == 68 => display_open(ui),
        MenuEv::Btn { index, .. } if index == jb::X => calibrate_from_room(ui, c),
        MenuEv::Btn { index, .. } if index == jb::BACK => display_open(ui),
        MenuEv::Key { code, .. } if host && code == KEY_TAB => step_net_game(ui, c),
        MenuEv::Key { code, .. } if host && code == 65 => crate::aids::set_host_rule(!crate::aids::host_rule()),
        MenuEv::Btn { index, .. } if host && index == jb::Y => step_net_game(ui, c),
        MenuEv::Key { code, .. } if code == KEY_ENTER || code == KEY_KP_ENTER || code == KEY_SPACE => press_start(ui, c),
        MenuEv::Key { code, .. } if code == KEY_ESCAPE => leave_room(ui, c),
        MenuEv::Btn { index, .. } if index == jb::A || index == jb::START => press_start(ui, c),
        MenuEv::Btn { index, .. } if index == jb::B => leave_room(ui, c),
        MenuEv::Click { x, y, right: false } => match click_button(ui, x, y) {
            Some(true) => press_start(ui, c),
            Some(false) => leave_room(ui, c),
            None => {}
        },
        MenuEv::Click { right: true, .. } => leave_room(ui, c),
        _ => {}
    }
}

fn step_net_game(ui: &mut Ui, c: &mut Ctx) {
    c.h.s.net_game = crate::settings::net_game_next(&c.h.s.net_game);
    ui.save_settings(c);
}

fn step_net_game_back(ui: &mut Ui, c: &mut Ctx) {
    for _ in 0..crate::settings::NET_GAMES.len() - 1 {
        c.h.s.net_game = crate::settings::net_game_next(&c.h.s.net_game);
    }
    ui.save_settings(c);
}

fn controller_step(ui: &mut Ui, c: &mut Ctx, d: i32) {
    let Some(key) = ui.lobby.room.as_mut().and_then(|r| r.step_controller(d)) else { return };
    if c.h.set_controls(&key) {
        ui.save_settings(c);
    }
    let mine = my_controller(c);
    if let Some(r) = ui.lobby.room.as_mut() {
        r.set_my_controller(mine);
    }
}

fn calibrate_from_room(ui: &mut Ui, c: &mut Ctx) {
    let pads = needs_calib(ui, c);
    if !pads.is_empty() {
        return room_calib(ui, c, pads, None);
    }
    super::calib::start(ui, c, true);
    if ui.calib.is_some() {
        ui.lobby.calibrating = true;
        ui.lobby.after_calib = None;
        ui.lobby.open = false;
    }
}

fn room_calib(ui: &mut Ui, c: &mut Ctx, pads: Vec<(i64, String)>, after: Option<bool>) {
    super::calib::start_for(ui, c, pads);
    if ui.calib.is_some() {
        ui.lobby.calibrating = true;
        ui.lobby.after_calib = after;
        ui.lobby.open = false;
        if crate::netplay::net_log() {
            eprintln!("vu_net: the room calibrates {} before {}", ui.calib.as_ref().map(|k| k.current_player()).unwrap_or_default(), match after { Some(true) => "Start Game", Some(false) => "Ready", None => "nothing" });
        }
    }
}

pub fn room_pads(ui: &Ui, c: &Ctx) -> Vec<(i64, String)> {
    let me = ui.net.as_ref().map(|n| n.my_name.clone()).filter(|n| !n.trim().is_empty()).unwrap_or_else(|| c.h.s.net_name.clone());
    let mut v: Vec<(i64, String)> = Vec::new();
    let d1 = c.h.pad_device();
    if d1 >= 0 && my_controller(c) != iq_lobby::Controller::Keyboard {
        v.push((d1, me));
    }
    let here: Vec<String> = ui.plan.iter().flat_map(|p| p.seats.iter().filter(|s| s.kind == "here").map(|s| s.name.trim().to_string())).collect();
    for (i, d) in c.h.plan_devices().into_iter().enumerate().skip(1) {
        if !v.iter().any(|x| x.0 == d) {
            v.push((d, here.get(i).cloned().filter(|n| !n.is_empty()).unwrap_or_else(|| format!("Player {}", i + 1))));
        }
    }
    for (k, dev) in ui.lobby.added_devs.iter().enumerate() {
        if let Some(d) = dev.strip_prefix("pad").and_then(|n| n.trim().parse::<i64>().ok()) {
            if !v.iter().any(|x| x.0 == d) && c.h.devices.iter().any(|x| x.id == d) {
                v.push((d, ui.lobby.added.get(k).map(|a| a.name.clone()).unwrap_or_default()));
            }
        }
    }
    v
}

pub fn needs_calib(ui: &Ui, c: &Ctx) -> Vec<(i64, String)> {
    room_pads(ui, c).into_iter().filter(|(d, _)| !super::calib::is_calibrated(c, &c.h.dev_name(*d))).collect()
}

pub const CALIBRATING_MARK: char = '~';

fn room_calib_device(ui: &Ui) -> Option<i64> {
    ui.calib.as_ref().filter(|_| ui.lobby.calibrating).and_then(|k| k.current())
}

pub fn wire_controls(ui: &Ui, c_pad: i64, controls: String) -> String {
    match room_calib_device(ui) {
        Some(d) if d == c_pad => format!("{CALIBRATING_MARK}{controls}"),
        _ => controls,
    }
}

pub fn here_wire(ui: &Ui) -> Vec<vu_net::proto::HerePlayer> {
    let now = room_calib_device(ui).map(|d| format!("pad{d}"));
    ui.lobby.added.iter().enumerate().map(|(k, p)| {
        let mut p = p.clone();
        if now.is_some() && ui.lobby.added_devs.get(k) == now.as_ref() {
            p.controls = format!("{CALIBRATING_MARK}{}", p.controls).chars().take(8).collect();
        }
        p
    }).collect()
}

fn calibrating_line(r: &iq_lobby::Room) -> Option<String> {
    let names: Vec<String> = r.who.iter().enumerate().filter(|(i, _)| Some(*i) != r.me).filter_map(|(_, w)| w.as_ref()).filter(|m| m.controller == room::calibrating()).map(|m| m.name.clone()).collect();
    if names.is_empty() {
        return None;
    }
    let who = names.join(", ");
    let is = if names.len() == 1 { "is" } else { "are" };
    Some(if r.is_host { format!("{who} {is} calibrating the pad: Start Game waits for them.") } else { format!("{who} {is} calibrating the pad: the game starts when everyone is ready.") })
}

fn display_open(ui: &mut Ui) {
    if let Some(p) = ui.lobby.room.as_mut().and_then(|r| r.display.as_mut()) {
        p.open();
    }
}

fn display_done(ui: &mut Ui) {
    if let Some(p) = ui.lobby.room.as_mut().and_then(|r| r.display.as_mut()) {
        p.close();
    }
}

fn display_input(ui: &mut Ui, ev: &MenuEv) -> bool {
    let Some(p) = ui.lobby.room.as_mut().and_then(|r| r.display.as_mut()).filter(|p| p.open) else { return false };
    let at = p.at;
    match *ev {
        MenuEv::Key { code, .. } if code == KEY_UP => p.move_row(-1),
        MenuEv::Key { code, .. } if code == KEY_DOWN => p.move_row(1),
        MenuEv::Key { code, .. } if code == KEY_LEFT => p.step(at, -1),
        MenuEv::Key { code, .. } if code == KEY_RIGHT => p.step(at, 1),
        MenuEv::Key { code, .. } if code == KEY_ENTER || code == KEY_KP_ENTER || code == KEY_ESCAPE => p.close(),
        MenuEv::Btn { index, .. } if index == jb::DPAD_UP => p.move_row(-1),
        MenuEv::Btn { index, .. } if index == jb::DPAD_DOWN => p.move_row(1),
        MenuEv::Btn { index, .. } if index == jb::DPAD_LEFT => p.step(at, -1),
        MenuEv::Btn { index, .. } if index == jb::DPAD_RIGHT => p.step(at, 1),
        MenuEv::Btn { index, .. } if index == jb::A || index == jb::B || index == jb::START => p.close(),
        _ => return matches!(ev, MenuEv::Key { .. } | MenuEv::Btn { .. }),
    }
    true
}

fn add_toggle(ui: &mut Ui) {
    if let Some(r) = ui.lobby.room.as_mut() {
        r.add_toggle();
        ui.lobby.add_typing = r.add_here.as_ref().is_some_and(|a| a.open);
    }
}

fn add_step(ui: &mut Ui, which: i32, d: i32) {
    if let Some(r) = ui.lobby.room.as_mut() {
        r.add_step(which, d);
    }
}

fn add_open(ui: &Ui) -> bool {
    ui.lobby.room.as_ref().is_some_and(|r| r.add_offered() && r.add_here.as_ref().is_some_and(|a| a.open))
}

fn add_input(ui: &mut Ui, c: &mut Ctx, ev: &MenuEv) -> bool {
    if !add_open(ui) {
        return false;
    }
    let typing = ui.lobby.add_typing;
    match ev {
        MenuEv::Text(t) if typing => {
            for ch in t.chars().filter(|ch| !ch.is_control()) {
                if ui.lobby.add_name.chars().count() < 12 {
                    ui.lobby.add_name.push(ch);
                }
            }
        }
        MenuEv::Text(_) => {}
        MenuEv::Key { code, .. } if *code == KEY_BACKSPACE => {
            ui.lobby.add_name.pop();
        }
        MenuEv::Key { code, .. } if *code == KEY_ENTER || *code == KEY_KP_ENTER => add_confirm(ui, c),
        MenuEv::Key { code, .. } if *code == KEY_ESCAPE => add_toggle(ui),
        MenuEv::Key { code, .. } if *code == KEY_LEFT => add_step(ui, 0, -1),
        MenuEv::Key { code, .. } if *code == KEY_RIGHT => add_step(ui, 0, 1),
        MenuEv::Key { code, .. } if *code == KEY_UP => add_step(ui, 1, -1),
        MenuEv::Key { code, .. } if *code == KEY_DOWN => add_step(ui, 1, 1),
        MenuEv::Btn { index, .. } if *index == jb::DPAD_LEFT => add_step(ui, 0, -1),
        MenuEv::Btn { index, .. } if *index == jb::DPAD_RIGHT => add_step(ui, 0, 1),
        MenuEv::Btn { index, .. } if *index == jb::DPAD_UP => add_step(ui, 1, -1),
        MenuEv::Btn { index, .. } if *index == jb::DPAD_DOWN => add_step(ui, 1, 1),
        MenuEv::Btn { index, .. } if *index == jb::A || *index == jb::START => add_confirm(ui, c),
        MenuEv::Btn { index, .. } if *index == jb::B => add_toggle(ui),
        MenuEv::Click { .. } => return false,
        _ => {}
    }
    true
}

fn free_colour_key(ui: &Ui) -> String {
    let mut taken: Vec<String> = vec![];
    if let Some(n) = ui.net.as_ref() {
        taken.push(n.my_colour.clone());
        taken.extend(n.players.iter().map(|p| p.colour.clone()));
        taken.extend(n.here.iter().map(|h| h.colour.clone()));
    }
    if let Some(p) = ui.plan.as_ref() {
        taken.extend(p.seats.iter().map(|s| s.colour.clone()));
        taken.push(p.colour.clone());
    }
    taken.extend(ui.lobby.added.iter().map(|a| a.colour.clone()));
    iq_sgwplay::seats::PLAYER_COLOURS.iter().map(|c| c.0).find(|k| !taken.iter().any(|t| t == k)).unwrap_or("").to_string()
}

fn add_confirm(ui: &mut Ui, c: &mut Ctx) {
    let raw = ui.lobby.add_name.trim().to_string();
    let Some(r) = ui.lobby.room.as_mut() else { return };
    r.add_name(&raw);
    let host = r.is_host;
    let Some(req) = r.add_confirm() else { return };
    let colour = free_colour_key(ui);
    let pad = req.device.strip_prefix("pad").and_then(|n| n.parse::<i64>().ok());
    if host {
        let mut plan = ui.plan.clone().filter(|p| p.mode == "host").unwrap_or_else(|| {
            let mut me = iq_sgwplay::seats::Seat::with(0, "here", if c.h.keyboard { "keyboard" } else { "" }, 0);
            me.name = c.h.s.net_name.clone();
            Plan::new("ultimate", "host", vec![me])
        });
        if plan.add_local(&req.device, req.screen, &req.name, &colour).is_none() {
            let mut s = iq_sgwplay::seats::Seat::with(plan.seats.len() as i64, "here", &req.device, req.screen);
            s.name = req.name.clone();
            s.colour = colour.clone();
            plan.seats.push(s);
        }
        let main = plan.main_seat().map_or(0, |s| s.screen);
        plan.share_screen = req.screen == main;
        c.h.apply_here_plan(&plan);
        ui.plan = Some(plan);
    } else {
        let mut plan = ui.plan.clone().filter(|p| p.mode == "join").unwrap_or_else(|| Plan::new("ultimate", "join", vec![]));
        plan.add_local(&req.device, req.screen, &req.name, &colour);
        ui.plan = Some(plan);
        let own = c.h.pad_device();
        if let (Some(p), true) = (pad, own >= 0 && my_controller(c) != iq_lobby::Controller::Keyboard) {
            c.h.plan_pads = vec![own, p];
            c.h.plan_teams = vec![0, 0];
            c.h.plan_names = vec![c.h.s.net_name.clone(), req.name.clone()];
            c.h.plan_colours = vec![String::new(), colour.clone()];
        }
    }
    ui.lobby.added.push(vu_net::proto::HerePlayer { name: req.name.clone(), colour, controls: "gamepad".into() });
    ui.lobby.added_devs.push(req.device.clone());
    ui.lobby.add_name.clear();
    ui.lobby.add_typing = false;
    if let Some(a) = ui.lobby.room.as_mut().and_then(|r| r.add_here.as_mut()) {
        let screen = a.screens.get(req.screen as usize).cloned().unwrap_or_else(|| format!("Monitor {}", req.screen + 1));
        a.note = if host && ui.plan.as_ref().is_some_and(|p| !p.share_screen) {
            format!("{} plays with {} in a second view on {}.", req.name, req.device_label, screen)
        } else {
            format!("{} plays with {} on this screen.", req.name, req.device_label)
        };
    }
}

fn forget_added(ui: &mut Ui) {
    ui.lobby.added.clear();
    ui.lobby.added_devs.clear();
    ui.lobby.add_name.clear();
    ui.lobby.add_typing = false;
}

fn add_here_tick(ui: &mut Ui, c: &Ctx) {
    let pads = if ui.lobby.demo_pads.is_empty() { pad_list(c) } else { ui.lobby.demo_pads.clone() };
    let mut taken = ui.lobby.added_devs.clone();
    let own = c.h.pad_device();
    if own >= 0 && my_controller(c) != iq_lobby::Controller::Keyboard {
        taken.push(format!("pad{own}"));
    }
    let free = iq_sgwplay::local::free_devices(&pads, &taken);
    if ui.lobby.monitors.is_empty() {
        ui.lobby.monitors = iq_sgwplay::local::monitor_names();
    }
    let mons = ui.lobby.monitors.clone();
    let full = 1 + ui.lobby.added.len() >= rules().max_here;
    if let Some(r) = ui.lobby.room.as_mut() {
        if full && !r.add_here.as_ref().is_some_and(|a| a.open) {
            r.add_here = None;
            ui.lobby.add_typing = false;
            return;
        }
        match r.add_here.as_mut() {
            None => r.add_here = Some(iq_lobby::AddHere::new(free, mons)),
            Some(a) if a.devices != free => a.set_devices(free),
            _ => {}
        }
        if !r.add_offered() {
            ui.lobby.add_typing = false;
        }
    }
}

pub fn room_tick(ui: &mut Ui, c: &mut Ctx) {
    use crate::netplay::{JoinScreen, NetRole};
    if let Some(d) = ui.lobby.demo.clone() {
        ui.net = Some(d);
    }
    if ui.lobby.calibrating && ui.calib.is_none() {
        ui.lobby.calibrating = false;
        let after = ui.lobby.after_calib.take();
        if ui.lobby.waiting {
            ui.lobby.open = true;
            ui.menu.visible = false;
            c.h.pad.paused = true;
            match after {
                Some(true) => press_start(ui, c),
                Some(false) => {
                    if let Some(r) = ui.lobby.room.as_mut().filter(|r| !r.me_ready()) {
                        r.toggle_ready();
                    }
                }
                None => {}
            }
        }
    }
    let mine = my_controller(c);
    let Some(n) = ui.net.clone() else {
        if ui.lobby.room.take().is_some_and(|r| !r.is_host) && ui.lobby.waiting {
            ui.lobby.open = false;
            ui.lobby.waiting = false;
            c.h.pad.paused = false;
        }
        return;
    };
    match n.role {
        Some(NetRole::Host) => {
            if !(ui.lobby.open && ui.lobby.waiting) {
                return;
            }
            match ui.lobby.room.as_mut() {
                Some(r) if r.is_host => room::sync(r, &n),
                _ => ui.lobby.room = Some(room::new_room(&n)),
            }
            let ts = ui.lobby.model.as_ref().and_then(|m| m.tailscale.clone());
            if let Some(r) = ui.lobby.room.as_mut() {
                r.choose_task(room::task_of_key(&c.h.s.net_game));
                r.set_my_controller(mine);
                room::set_words(r, c.h.hint_kind());
                if r.display.is_none() {
                    r.display = Some(iq_lobby::DisplayPanel::new(room::GAME, &[n.my_name.clone()], display_views(), vec![]));
                }
                r.addresses = room::host_addresses(&n, ts);
            }
            calib_words(ui, c);
            add_here_tick(ui, c);
            if !n.host_started {
                ui.lobby.back_pending = false;
            }
            if n.host_started && !ui.lobby.back_pending {
                ui.lobby.open = false;
                ui.lobby.waiting = false;
                c.h.pad.paused = false;
            }
        }
        Some(NetRole::Join) => {
            if let Some(why) = (n.phase == crate::netplay::NetPhase::Failed).then(|| room::password_words(&n.line)).flatten() {
                if !ui.lobby.room.as_ref().is_some_and(|r| r.asking_password()) {
                    let mut r = room::new_room(&n);
                    r.ask_password(&why);
                    ui.lobby.room = Some(r);
                    ui.lobby.password.clear();
                }
                if !ui.lobby.open {
                    ui.lobby.open = true;
                    ui.lobby.waiting = true;
                    ui.lobby.field = None;
                    ui.menu.visible = false;
                    c.h.pad.paused = true;
                }
                return;
            }
            if n.phase == crate::netplay::NetPhase::Failed && crate::netplay::unreachable_line(&n.line) {
                if !ui.lobby.room.as_ref().is_some_and(|r| !r.is_host && r.note == n.line) {
                    let mut r = room::new_room(&n);
                    r.connected = false;
                    r.note = n.line.clone();
                    ui.lobby.room = Some(r);
                }
                if !ui.lobby.open {
                    ui.lobby.open = true;
                    ui.lobby.waiting = true;
                    ui.lobby.field = None;
                    ui.menu.visible = false;
                    c.h.pad.paused = true;
                }
                return;
            }
            let want = n.join_screen == JoinScreen::Waiting && !n.host_started;
            let closed = ui.lobby.room.as_ref().is_some_and(|r| r.closed());
            if want && !closed {
                match ui.lobby.room.as_mut() {
                    Some(r) if !r.is_host => {
                        if r.started() {
                            r.back_to_room(None);
                        }
                        room::sync(r, &n)
                    }
                    _ => ui.lobby.room = Some(room::new_room(&n)),
                }
                if let Some(r) = ui.lobby.room.as_mut() {
                    r.set_my_controller(mine.clone());
                    room::set_words(r, c.h.hint_kind());
                    if r.display.is_none() {
                        r.display = Some(iq_lobby::DisplayPanel::new(room::GAME, &[n.my_name.clone()], display_views(), vec![]));
                    }
                }
                calib_words(ui, c);
                add_here_tick(ui, c);
                if !ui.lobby.open && ui.calib.is_none() {
                    ui.lobby.open = true;
                    ui.lobby.waiting = true;
                    ui.lobby.field = None;
                    ui.menu.visible = false;
                    c.h.pad.paused = true;
                }
            } else if !want && ui.lobby.waiting && ui.lobby.room.as_ref().is_some_and(|r| !r.is_host) {
                if let Some(r) = ui.lobby.room.as_mut() {
                    r.started_by_host();
                }
                ui.lobby.open = false;
                ui.lobby.waiting = false;
                c.h.pad.paused = false;
            }
        }
        _ => {}
    }
}

fn calib_words(ui: &mut Ui, c: &Ctx) {
    let need = !needs_calib(ui, c).is_empty();
    let kind = c.h.hint_kind();
    let Some(r) = ui.lobby.room.as_mut() else { return };
    let pads = c.h.pad_choices();
    r.set_pads_here(!pads.is_empty());
    r.set_controller_choices(if pads.is_empty() { vec![] } else { c.h.controls_options() }, &c.h.controls_now());
    r.words.calibrate = if need { iq_pad::hints::with_key(room::CALIBRATE_NEEDED, &room::CALIBRATE_KEY, kind) } else { room::CALIBRATE_PAD.into() };
    let line = calibrating_line(r);
    r.status_line = line;
}

pub fn demo(ui: &mut Ui, c: &mut Ctx) {
    let Ok(kind) = std::env::var("VU_HOSTJOIN_DEMO") else { return };
    if kind.starts_with("calib") {
        return calib_demo(ui, c, &kind);
    }
    use crate::netplay::{HereRow, NetPhase, NetRole, NetStatus, Place, PlayerRow};
    let ts = iq_sgwplay::tailscale::SelfInfo { host: "my-desk".into(), dns: "my-desk.tail1234.ts.net".into(), addr: "100.101.102.103".into() };
    c.h.s.net_name = "Ann".into();
    match kind.as_str() {
        "choose" => {
            ui.lobby.demo_pads = vec![PadInfo { path: "pad1".into(), name: "Gamepad 2".into() }];
            open(ui, c, "");
            if let Some(m) = ui.lobby.model.as_mut() {
                m.set_pads(ui.lobby.demo_pads.clone());
            }
        }
        "setup" | "setup_host" | "setup_join" => {
            ui.lobby.demo_pads = vec![PadInfo { path: "pad1".into(), name: "Gamepad 2".into() }];
            open(ui, c, "");
            let Some(m) = ui.lobby.model.as_mut() else { return };
            m.set_pads(ui.lobby.demo_pads.clone());
            m.choose(if kind == "setup_join" { "join" } else { "host" });
            m.set_row_name(0, "Ann");
            m.add_here();
            m.set_row_name(1, "Bo");
            if kind != "setup_join" {
                m.step_net(1);
            }
            if kind != "setup" {
                m.next();
                m.addresses = vec![("192.168.1.20".into(), "local network".into())];
                m.tailscale = Some(ts);
            }
        }
        "host" | "join" | "typed" => {
            open(ui, c, "");
            let Some(m) = ui.lobby.model.as_mut() else { return };
            m.without_setup();
            m.addresses = vec![("192.168.1.20".into(), "local network".into())];
            if kind == "host" {
                m.set_mode_key("host");
                m.tailscale = Some(ts);
                m.addresses = vec![("192.168.1.20".into(), "local network".into())];
                m.set_name(0, "Ann");
                m.set_colour(0, 1);
            } else {
                m.set_mode_key("join");
                m.saved = vec!["my-desk".into(), "100.101.102.103".into()];
                let g = iq_sgwplay::browser::FoundGame { address: "192.168.1.20".into(), port: 47070, game: "ultimate".into(), name: "Ann".into(), title: "Ultimate".into(), joined: Some(1), free: Some(3), seen: std::time::Instant::now(), colours: vec![], release: None, locked: false };
                m.set_found(vec![g]);
                m.set_join_name("Cy");
                m.set_join_colour(2);
                if kind == "typed" {
                    m.set_address("my-desk");
                    ui.lobby.field = fields(m).iter().position(|f| f.0 == Field::Address);
                }
            }
        }
        _ => {
            let row = |n: u8, name: &str, seat: i8, host: bool, colour: &str, controls: &str| PlayerRow { n, name: name.into(), seat, you: host, host, rtt_ms: 0.0, controls: controls.into(), colour: colour.into(), ready: !host };
            let mut st = NetStatus { role: Some(NetRole::Host), phase: NetPhase::Playing, my_name: "Ann".into(), host_name: "Ann".into(), my_colour: "sky".into(), port: 47070, addresses: vec!["192.168.1.20".into(), "100.101.102.103".into()], ..Default::default() };
            st.players = vec![row(0, "Ann", 0, true, "sky", "Keyboard and mouse"), row(1, "Cy", 2, false, "green", "Pad Alpha"), row(2, "Di", 3, false, "pink", "Keyboard and mouse")];
            st.here = vec![HereRow { seat: 1, of: 0, name: "Bo".into(), colour: "orange".into(), controls: "gamepad".into() }, HereRow { seat: 4, of: 2, name: "Ed".into(), colour: "yellow".into(), controls: "gamepad".into() }];
            st.places = (0..6).map(|i| Place { seat: i, label: format!("Place {}", i + 1), who: None, open: i > 0 }).collect();
            st.host_settings = vec!["task=p_breakaway".into()];
            ui.lobby.model = Some(LobbyModel::new(rules(), None, "Ann", vec![], 2).with_colours(colours()));
            if let Some(m) = ui.lobby.model.as_mut() {
                m.tailscale = Some(ts);
            }
            ui.lobby.demo = Some(st);
            ui.lobby.demo_pads = vec![PadInfo { path: "pad1".into(), name: "Gamepad 2".into() }];
            ui.lobby.monitors = vec!["Monitor 1 (DP-1, 2560x1440)".into(), "Monitor 2 (HDMI-1, 1920x1080)".into()];
            ui.lobby.added = vec![vu_net::proto::HerePlayer { name: "Bo".into(), colour: "orange".into(), controls: "gamepad".into() }];
            open_waiting(ui, c);
            room_tick(ui, c);
            if kind == "room_add" {
                add_toggle(ui);
                ui.lobby.add_name = "Fay".into();
            }
        }
    }
}

fn calib_demo(ui: &mut Ui, c: &mut Ctx, kind: &str) {
    use crate::netplay::{JoinScreen, NetPhase, NetRole, NetStatus, Place, PlayerRow};
    let row = |n: u8, name: &str, seat: i8, you: bool, host: bool, colour: &str, controls: &str, ready: bool| PlayerRow { n, name: name.into(), seat, you, host, rtt_ms: 0.0, controls: controls.into(), colour: colour.into(), ready };
    c.h.s.calibrated.clear();
    if !c.h.devices.iter().any(|d| d.id == 0) {
        c.h.devices.push(crate::input::Dev { id: 0, name: "Xbox 360 Controller".into(), raw: Default::default(), entity: None });
    }
    if let Some(k) = c.h.pad_choices().into_iter().find(|p| p.2 == 0).map(|p| p.0) {
        c.h.set_controls(&k);
    }
    let join = kind.starts_with("calib_join");
    let mut st = if join {
        let mut st = NetStatus { role: Some(NetRole::Join), phase: NetPhase::Joined, my_name: "Cy".into(), my_n: 1, my_seat: 1, host_name: "Ann".into(), my_colour: "green".into(), port: 47070, join_screen: JoinScreen::Waiting, ..Default::default() };
        st.players = vec![row(0, "Ann", 0, false, true, "sky", "Xbox 360 Controller", false), row(1, "Cy", 1, true, false, "green", "Xbox 360 Controller", false)];
        c.h.s.net_name = "Cy".into();
        st
    } else {
        let mut st = NetStatus { role: Some(NetRole::Host), phase: NetPhase::Playing, my_name: "Ann".into(), host_name: "Ann".into(), my_colour: "sky".into(), port: 47070, addresses: vec!["192.168.1.20".into(), "100.101.102.103".into()], ..Default::default() };
        let cy = if kind == "calib_seen" { format!("{CALIBRATING_MARK}Pad Alpha") } else { "Pad Alpha".into() };
        st.players = vec![row(0, "Ann", 0, true, true, "sky", "Xbox 360 Controller", false), row(1, "Cy", 2, false, false, "green", &cy, kind != "calib_seen")];
        c.h.s.net_name = "Ann".into();
        st
    };
    st.places = (0..4).map(|i| Place { seat: i, label: format!("Place {}", i + 1), who: None, open: i > 0 }).collect();
    st.host_settings = vec!["task=p_breakaway".into()];
    if kind == "calib_two" {
        c.h.devices.push(crate::input::Dev { id: 1, name: "Wireless Controller".into(), raw: Default::default(), entity: None });
        ui.lobby.added = vec![vu_net::proto::HerePlayer { name: "Bo".into(), colour: "orange".into(), controls: "gamepad".into() }];
        ui.lobby.added_devs = vec!["pad1".into()];
        st.here = vec![crate::netplay::HereRow { seat: 1, of: 0, name: "Bo".into(), colour: "orange".into(), controls: "gamepad".into() }];
    }
    if kind == "calib_seen" {
        c.h.s.calibrated = "Xbox 360 Controller;".into();
    }
    ui.lobby.model = Some(LobbyModel::new(rules(), None, &st.my_name, vec![], 1).with_colours(colours()));
    ui.lobby.demo = Some(st);
    open_waiting(ui, c);
    room_tick(ui, c);
    room_tick(ui, c);
    let skip = |ui: &mut Ui, c: &mut Ctx| {
        super::calib::tick(ui, c, super::calib::QUIET + 0.1);
        super::calib::input(ui, c, MenuEv::Key { code: KEY_ESCAPE, ctrl: false, shift: false, alt: false });
    };
    match kind {
        "calib_start" | "calib_two" | "calib_join_calib" | "calib_join_ready" => {
            press_start(ui, c);
            if kind == "calib_two" || kind == "calib_join_ready" {
                skip(ui, c);
            }
        }
        "calib_host_back" => {
            calibrate_from_room(ui, c);
            skip(ui, c);
        }
        _ => {}
    }
    room_tick(ui, c);
}

const OK_BTN: (f32, f32, f32, f32) = (970.0, 804.0, 140.0, 36.0);
const CANCEL_BTN: (f32, f32, f32, f32) = (1130.0, 804.0, 100.0, 36.0);

pub fn click_button(ui: &Ui, x: f32, y: f32) -> Option<bool> {
    if ui.lobby.waiting {
        let (dx, dy) = design_xy_in(ui, x, y, room::DESIGN);
        return room::button_at(&room_view(ui), dx, dy).map(|b| b == room::Button::Start);
    }
    let (dx, dy) = design_xy(ui, x, y);
    let inside = |r: (f32, f32, f32, f32)| dx >= r.0 && dx <= r.0 + r.2 && dy >= r.1 && dy <= r.1 + r.3;
    if inside(OK_BTN) {
        Some(true)
    } else if inside(CANCEL_BTN) {
        Some(false)
    } else {
        None
    }
}

fn design_xy(ui: &Ui, x: f32, y: f32) -> (f32, f32) {
    design_xy_in(ui, x, y, bevy::prelude::Vec2::new(1600.0, 900.0))
}

fn design_xy_in(ui: &Ui, x: f32, y: f32, design: bevy::prelude::Vec2) -> (f32, f32) {
    let size = ui.size / crate::canvas::ui_scale(ui.size).max(0.1);
    let k = (size.x / design.x).min(size.y / design.y);
    let ofs = (size - design * k) * 0.5;
    ((x - ofs.x) / k, (y - ofs.y) / k)
}

const PANEL: (f32, f32) = (350.0, 40.0);
const ROWS_Y: f32 = 168.0;
const ROW_H: f32 = 44.0;
const LIST_Y: f32 = 184.0;
const LIST_N: usize = 6;
const LINE_H: f32 = 28.0;
const ADDR_Y: f32 = 384.0;
const JOIN_NAME_Y: f32 = 424.0;
const ADDR_X: f32 = 230.0;
pub const ADDRESS_HINT: &str = "192.168.1.20, a Tailscale name like my-desk, or 100.101.102.103";
const OTHERS_X: f32 = 150.0;
const OTHERS_W: f32 = 520.0;

fn shown_rows(v: &iq_sgwplay::lobby::LobbyView) -> Vec<usize> {
    (0..v.rows.len()).filter(|&i| v.name_states.get(i).is_none_or(|&s| s != -2)).collect()
}

type Bx = (f32, f32, f32, f32);

fn inside(b: Bx, x: f32, y: f32) -> bool {
    x >= b.0 && x <= b.0 + b.2 && y >= b.1 && y <= b.1 + b.3
}

const BACK_BTN: Bx = (370.0, 804.0, 100.0, 36.0);
const HOST_BTN: Bx = (410.0, 250.0, 370.0, 170.0);
const JOIN_BTN: Bx = (820.0, 250.0, 370.0, 170.0);

fn net_step(v: &iq_sgwplay::lobby::LobbyView) -> bool {
    v.setup.back && !v.setup.on
}
const SETUP_Y: f32 = 160.0;
const SETUP_H: f32 = 48.0;

#[derive(Clone, Copy, Debug, Default, PartialEq)]
struct SetupRowBoxes {
    y: f32,
    name: Option<Bx>,
    device: Option<Bx>,
    screen: Option<Bx>,
    count: Option<Bx>,
    remove: Option<Bx>,
}

struct SetupLayout {
    rows: Vec<SetupRowBoxes>,
    add_here: Option<Bx>,
    add_net: Option<Bx>,
    undo: Option<Bx>,
    hint_y: f32,
    note_y: f32,
}

fn setup_layout(v: &iq_sgwplay::lobby::LobbyView) -> SetupLayout {
    let x0 = PANEL.0;
    let rows: Vec<SetupRowBoxes> = v.setup.rows.iter().enumerate().map(|(k, r)| {
        let y = SETUP_Y + k as f32 * SETUP_H;
        let mut b = SetupRowBoxes { y, ..Default::default() };
        if r.kind == 2 {
            b.count = Some((x0 + 115.0, y + 3.0, 220.0, 34.0));
        } else {
            b.name = Some((x0 + 115.0, y + 5.0, 150.0, 30.0));
            b.device = Some((x0 + 410.0, y + 3.0, 220.0, 34.0));
            if !r.screen.is_empty() {
                b.screen = Some((x0 + 640.0, y + 3.0, 180.0, 34.0));
            }
        }
        if r.removable {
            b.remove = Some((x0 + 826.0, y + 5.0, 70.0, 30.0));
        }
        b
    }).collect();
    let ya = SETUP_Y + rows.len() as f32 * SETUP_H + 8.0;
    let mut x = x0 + 20.0;
    let mut add = |t: &str| {
        if t.is_empty() {
            return None;
        }
        let w = (super::canvas::measure(t, 15.0) + 32.0).max(200.0);
        let b = (x, ya, w, 34.0);
        x += w + 12.0;
        Some(b)
    };
    let add_here = add(&v.setup.add_here);
    let add_net = add(&v.setup.add_net);
    let undo = add(&v.setup.undo);
    let below = if add_here.is_some() || add_net.is_some() || undo.is_some() { ya + 60.0 } else { ya + 18.0 };
    let (hint_y, note_y) = if v.setup.add_here_hint.is_empty() { (0.0, below) } else { (below, below + 24.0) };
    SetupLayout { rows, add_here, add_net, undo, hint_y, note_y }
}

fn chips(v: &iq_sgwplay::lobby::LobbyView) -> Vec<(usize, Bx)> {
    let y = chips_y(v);
    let mut x = PANEL.0 + 20.0;
    v.modes.iter().enumerate().map(|(i, t)| {
        let tw = (super::canvas::measure(t, 15.0) + 28.0).max(110.0);
        let b = (x, y, tw, 34.0);
        x += tw + 8.0;
        (i, b)
    }).collect()
}

fn chips_y(v: &iq_sgwplay::lobby::LobbyView) -> f32 {
    if net_step(v) { 96.0 } else { 116.0 }
}

fn chooser_step(b: Bx, x: f32) -> i64 {
    if x < b.0 + 36.0 { -1 } else { 1 }
}

fn board_keys(n: usize) -> Vec<Bx> {
    let (bx, by) = (PANEL.0 + 120.0, 446.0);
    (0..n).map(|i| {
        let (row, col, wide) = if i < 40 { (i / 10, i % 10, 1) } else { (4, (i - 40) * 2, 2) };
        (bx + col as f32 * 66.0, by + row as f32 * 44.0, wide as f32 * 66.0 - 4.0, 40.0)
    }).collect()
}

const BOARD: Bx = (450.0, 380.0, 700.0, 330.0);

#[derive(Clone, Copy, Debug, PartialEq)]
enum Swatch {
    Seat(usize),
    Row(usize),
    Join,
}

fn shown(pc: &str) -> Vec<(usize, char)> {
    pc.chars().enumerate().filter(|(_, ch)| *ch != '-').collect()
}

fn swatches(v: &iq_sgwplay::lobby::LobbyView) -> Vec<(Swatch, usize, f32, f32, f32, char)> {
    let mut out = vec![];
    let x0 = PANEL.0;
    if v.setup.on {
        for (row, r) in v.setup.rows.iter().enumerate() {
            for (n, (k, ch)) in shown(&r.pcolours).into_iter().enumerate() {
                out.push((Swatch::Row(row), k, x0 + 285.0 + n as f32 * 17.0, SETUP_Y + row as f32 * SETUP_H + 20.0, 7.0, ch));
            }
        }
    } else if v.join {
        for (n, (k, ch)) in shown(&v.join_pcolours).into_iter().enumerate() {
            out.push((Swatch::Join, k, x0 + 690.0 + n as f32 * 26.0, JOIN_NAME_Y + 15.0, 9.0, ch));
        }
    } else {
        for (slot, i) in shown_rows(v).into_iter().enumerate() {
            for (n, (k, ch)) in shown(&v.rows[i].pcolours).into_iter().enumerate() {
                out.push((Swatch::Seat(i), k, x0 + 772.0 + n as f32 * 17.0, ROWS_Y + slot as f32 * ROW_H + 20.0, 7.0, ch));
            }
        }
    }
    out
}

fn next_free(pc: &str) -> Option<usize> {
    let ch: Vec<char> = pc.chars().collect();
    let n = ch.len();
    let at = ch.iter().position(|&c| c == 'c').map_or(n.max(1) - 1, |p| p);
    (1..=n).map(|d| (at + d) % n).find(|&k| ch[k] == '.')
}

fn choose_colour(m: &mut LobbyModel, who: Option<Swatch>, k: Option<usize>) {
    let v = m.view();
    let who = who.or(match m.focus {
        iq_sgwplay::lobby::Focus::Row(r) if v.setup.on && v.setup.rows.get(r).is_some_and(|x| !x.pcolours.is_empty()) => Some(Swatch::Row(r)),
        _ if v.setup.on => Some(Swatch::Row(0)),
        _ if v.join => Some(Swatch::Join),
        iq_sgwplay::lobby::Focus::Who(i) if v.rows.get(i).is_some_and(|r| !r.pcolours.is_empty()) => Some(Swatch::Seat(i)),
        _ => v.rows.iter().position(|r| !r.pcolours.is_empty()).map(Swatch::Seat),
    });
    match who {
        Some(Swatch::Seat(i)) => {
            if let Some(k) = k.or_else(|| next_free(&v.rows[i].pcolours)) {
                m.set_colour(i, k);
            }
        }
        Some(Swatch::Row(r)) => {
            if let Some(k) = k.or_else(|| v.setup.rows.get(r).and_then(|x| next_free(&x.pcolours))) {
                m.set_row_colour(r, k);
            }
        }
        Some(Swatch::Join) => {
            if let Some(k) = k.or_else(|| next_free(&v.join_pcolours)) {
                m.set_join_colour(k);
            }
        }
        None => {}
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Field {
    Name(usize),
    Port,
    HostPw,
    Address,
    JoinName,
    JoinPw,
}

fn fields(m: &LobbyModel) -> Vec<(Field, String)> {
    if m.in_setup() {
        return m.setup_rows().iter().filter_map(|r| r.1).map(|i| (Field::Name(i), m.plan.seats[i].name.clone())).collect();
    }
    let set = m.step().is_some();
    if m.mode_key() == "join" {
        if set {
            return vec![(Field::Address, m.plan.address.clone()), (Field::JoinPw, m.plan.password.clone())];
        }
        return vec![(Field::Address, m.plan.address.clone()), (Field::JoinName, m.plan.name.clone()), (Field::JoinPw, m.plan.password.clone())];
    }
    if set {
        return if m.mode_key() == "host" && m.net_count() > 0 { vec![(Field::Port, m.plan.port.to_string()), (Field::HostPw, m.plan.password.clone())] } else { vec![] };
    }
    let mut v: Vec<(Field, String)> = (0..m.plan.seats.len()).map(|i| (Field::Name(i), m.plan.seats[i].name.clone())).collect();
    if m.mode_key() == "host" {
        v.push((Field::Port, m.plan.port.to_string()));
        v.push((Field::HostPw, m.plan.password.clone()));
    }
    v
}

fn set_field(m: &mut LobbyModel, f: Field, t: &str) {
    match f {
        Field::Name(i) => m.set_name(i, t),
        Field::Port => m.set_port(t),
        Field::HostPw => m.set_host_password(t),
        Field::Address => m.set_address(t),
        Field::JoinName => m.set_join_name(t),
        Field::JoinPw => m.set_join_password(t),
    }
}

fn pad_name(index: i64) -> Option<&'static str> {
    Some(match index {
        jb::A => "a",
        jb::B => "b",
        jb::X => "x",
        jb::Y => "y",
        jb::START => "start",
        jb::DPAD_UP => "up",
        jb::DPAD_DOWN => "down",
        jb::DPAD_LEFT => "left",
        jb::DPAD_RIGHT => "right",
        jb::LEFT_SHOULDER => "lb",
        jb::RIGHT_SHOULDER => "rb",
        jb::BACK => "back",
        _ => return None,
    })
}

pub fn tick(ui: &mut Ui, c: &mut Ctx) {
    if !ui.lobby.open {
        return;
    }
    let pads = pad_list(c);
    let joined_colours: Option<Vec<String>> = ui.net.as_ref().filter(|n| n.role == Some(crate::netplay::NetRole::Host)).map(|n| n.players.iter().filter(|p| !p.host && !p.colour.is_empty()).map(|p| p.colour.clone()).collect());
    let l = &mut ui.lobby;
    let Some(m) = l.model.as_mut() else { return };
    if let Some(t) = joined_colours.filter(|_| m.mode_key() == "host") {
        if m.taken_elsewhere != t {
            m.set_taken_elsewhere(t);
        }
    }
    if pads.len() != l.pads_n {
        l.pads_n = pads.len();
        m.set_pads(pads);
    }
    if let Some(b) = l.browser.as_mut() {
        let now = std::time::Instant::now();
        b.poll(now);
        b.expire(now);
        let g = b.games();
        if g.len() != l.found_n {
            l.found_n = g.len();
            m.set_found(g);
        }
    }
}

pub fn input(ui: &mut Ui, c: &mut Ctx, ev: MenuEv) {
    if ui.lobby.waiting {
        room_input(ui, c, ev);
        return;
    }
    let locked = locked_seats(ui);
    let before: Vec<iq_sgwplay::seats::Seat> = ui.lobby.model.as_ref().map(|m| m.plan.seats.clone()).unwrap_or_default();
    let shape = |ui: &Ui| ui.lobby.model.as_ref().map(|m| (m.step(), m.setup_rows().len(), m.mode_key()));
    let was = shape(ui);
    let out = form_input(ui, c, ev);
    if shape(ui) != was {
        ui.lobby.field = None;
    }
    if let Some(m) = ui.lobby.model.as_mut().filter(|m| m.mode_key() == "host") {
        for &i in locked.iter().filter(|&&i| i < before.len()) {
            if m.plan.seats.get(i).is_some_and(|s| s.kind != before[i].kind || s.device != before[i].device) {
                m.plan.seats[i] = before[i].clone();
                let name = before[i].name.clone();
                m.set_name(i, &name);
                m.pad_seen = "That seat is a joined player's: it stays theirs".into();
            }
        }
    }
    let Some(out) = out else { return };
    if crate::netplay::debug_log() {
        if let Some(m) = ui.lobby.model.as_ref() {
            eprintln!("[lobby] mode {} focus {:?} seats {:?} trouble {:?} -> {}", m.mode_key(), m.focus, m.plan.seats.iter().map(|s| format!("{}:{}", s.kind, s.device)).collect::<Vec<_>>(), m.trouble, match out { Outcome::Accept => "accept", Outcome::Cancel => "cancel", Outcome::None => "-" });
        }
    }
    match out {
        Outcome::Cancel => {
            ui.lobby.open = false;
            c.h.pad.paused = false;
            ui.open_menu(c);
        }
        Outcome::Accept => accept(ui, c),
        Outcome::None => {}
    }
}

pub fn locked_seats(ui: &Ui) -> Vec<usize> {
    let n = joined(ui);
    let Some(m) = ui.lobby.model.as_ref() else { return vec![] };
    if n == 0 || m.mode_key() != "host" {
        return vec![];
    }
    (0..m.plan.seats.len()).filter(|&i| m.plan.seats[i].kind == "net").take(n).collect()
}

fn setup_click(m: &mut LobbyModel, v: &iq_sgwplay::lobby::LobbyView, dx: f32, dy: f32) -> Option<Option<Field>> {
    use iq_sgwplay::lobby::Focus;
    let l = setup_layout(v);
    let hit = |b: Option<Bx>| b.filter(|b| inside(*b, dx, dy));
    for (k, b) in l.rows.iter().enumerate() {
        if hit(b.remove).is_some() {
            m.remove_row(k);
            return Some(None);
        }
        if hit(b.name).is_some() {
            m.focus = Focus::Row(k);
            return Some(m.setup_rows().get(k).and_then(|r| r.1).map(Field::Name));
        }
        if let Some(c) = hit(b.device) {
            m.focus = Focus::Row(k);
            m.step_row_device(k, chooser_step(c, dx));
            return Some(None);
        }
        if let Some(c) = hit(b.screen) {
            m.focus = Focus::Row(k);
            m.step_row_screen(k, chooser_step(c, dx));
            return Some(None);
        }
        if let Some(c) = hit(b.count) {
            m.focus = Focus::Row(k);
            m.step_net(chooser_step(c, dx));
            return Some(None);
        }
    }
    if hit(l.add_here).is_some() {
        m.add_here();
        return Some(None);
    }
    if hit(l.add_net).is_some() {
        m.add_net();
        return Some(None);
    }
    if hit(l.undo).is_some() {
        m.undo_add();
        return Some(None);
    }
    None
}

fn setup_key(m: &mut LobbyModel, name: &str) -> (Option<Field>, Outcome) {
    use iq_sgwplay::lobby::Focus;
    if name == "a" {
        if let Focus::Row(k) = m.focus {
            if let Some(i) = m.setup_rows().get(k).and_then(|r| r.1) {
                return (Some(Field::Name(i)), Outcome::None);
            }
        }
    }
    let seen = m.pad_seen.clone();
    let out = m.pad_pressed("keys", name, false);
    m.pad_seen = seen;
    (None, out)
}

fn form_input(ui: &mut Ui, c: &mut Ctx, ev: MenuEv) -> Option<Outcome> {
    if let MenuEv::Click { x, y, right } = ev {
        if right {
            if let Some(m) = ui.lobby.model.as_mut().filter(|m| matches!(m.step(), Some(iq_sgwplay::lobby::Step::Network | iq_sgwplay::lobby::Step::Players))) {
                m.back();
                return None;
            }
            return Some(Outcome::Cancel);
        }
        let (dx, dy) = design_xy(ui, x, y);
        if let Some(m) = ui.lobby.model.as_mut() {
            let v = m.view();
            if v.setup.choose {
                if inside(HOST_BTN, dx, dy) {
                    m.choose("host");
                    return None;
                }
                if inside(JOIN_BTN, dx, dy) {
                    m.choose("join");
                    return None;
                }
                return if inside(CANCEL_BTN, dx, dy) { Some(Outcome::Cancel) } else { None };
            }
            if v.board.open {
                if let Some(i) = board_keys(v.board.labels.len()).iter().position(|b| inside(*b, dx, dy)) {
                    return Some(m.board_click(i));
                }
                return None;
            }
            if let Some(&(who, k, ..)) = swatches(&v).iter().find(|s| (dx - s.2).powi(2) + (dy - s.3).powi(2) <= (s.4 + 2.0).powi(2)) {
                choose_colour(m, Some(who), Some(k));
                return None;
            }
            if v.setup.on {
                if let Some(f) = setup_click(m, &v, dx, dy) {
                    ui.lobby.field = f.and_then(|f| fields(m).iter().position(|x| x.0 == f));
                    return None;
                }
            }
            if v.setup.back && inside(BACK_BTN, dx, dy) {
                m.back();
                return None;
            }
            if let Some(&(i, _)) = chips(&v).iter().find(|c| inside(c.1, dx, dy)) {
                m.set_mode(i);
                return None;
            }
            let x0 = PANEL.0;
            let inside = |b: (f32, f32, f32, f32)| dx >= b.0 && dx <= b.0 + b.2 && dy >= b.1 && dy <= b.1 + b.3;
            if v.join {
                for i in 0..v.found.len().min(LIST_N) {
                    if inside((x0 + 20.0, LIST_Y + i as f32 * LINE_H, 860.0, LINE_H)) {
                        m.pick_found(i);
                        m.focus = iq_sgwplay::lobby::Focus::Found(i);
                        return None;
                    }
                }
            }
            if v.host && !v.layout_text.is_empty() {
                let y = ROWS_Y + shown_rows(&v).len() as f32 * ROW_H + 4.0;
                if inside((x0 + OTHERS_X, y, 40.0, 34.0)) {
                    m.step_layout(-1);
                    return None;
                }
                if inside((x0 + OTHERS_X + OTHERS_W - 40.0, y, 40.0, 34.0)) {
                    m.step_layout(1);
                    return None;
                }
            }
            let boxes: Vec<(Field, (f32, f32, f32, f32))> = if v.join {
                vec![(Field::JoinName, (x0 + 100.0, JOIN_NAME_Y, 160.0, 30.0)), (Field::Address, (x0 + ADDR_X, ADDR_Y, 900.0 - ADDR_X - 20.0, 30.0)), (Field::JoinPw, (x0 + 360.0, JOIN_NAME_Y, 300.0, 30.0))]
            } else {
                shown_rows(&v).into_iter().enumerate().map(|(slot, i)| (Field::Name(i), (x0 + 470.0, ROWS_Y + slot as f32 * ROW_H + 5.0, 150.0, 30.0))).collect()
            };
            if let Some(f) = boxes.iter().find(|b| dx >= b.1 .0 && dx <= b.1 .0 + b.1 .2 && dy >= b.1 .1 && dy <= b.1 .1 + b.1 .3).map(|b| b.0) {
                ui.lobby.field = fields(m).iter().position(|x| x.0 == f);
                return None;
            }
        }
        let hit = click_button(ui, x, y);
        let ok = ui.lobby.model.as_ref()?.ok_enabled();
        return match hit {
            Some(true) => Some(if ok { Outcome::Accept } else { Outcome::None }),
            Some(false) => Some(Outcome::Cancel),
            None => None,
        };
    }
    let out;
    {
        let Some(m) = ui.lobby.model.as_mut() else { return None };
        match ev {
            MenuEv::Text(t) => {
                if let Some(i) = ui.lobby.field {
                    let fs = fields(m);
                    if let Some((f, cur)) = fs.get(i) {
                        let mut s = cur.clone();
                        s.push_str(&t.chars().filter(|ch| !ch.is_control()).collect::<String>());
                        set_field(m, *f, &s);
                    }
                }
                return None;
            }
            MenuEv::Btn { index, dev } => {
                let Some(name) = pad_name(index) else { return None };
                out = m.pad_pressed(&format!("pad{dev}"), name, false);
            }
            MenuEv::Key { code, ctrl, .. } => {
                if let Some(i) = ui.lobby.field {
                    if code == KEY_BACKSPACE {
                        let fs = fields(m);
                        if let Some((f, cur)) = fs.get(i) {
                            let mut s = cur.clone();
                            s.pop();
                            set_field(m, *f, &s);
                        }
                        return None;
                    }
                    if code == KEY_ENTER || code == KEY_KP_ENTER || code == KEY_ESCAPE {
                        ui.lobby.field = None;
                        return None;
                    }
                }
                if code == KEY_C && !ctrl && ui.lobby.field.is_none() {
                    choose_colour(m, None, None);
                    return None;
                }
                if code == KEY_DELETE && ui.lobby.field.is_none() && m.in_setup() {
                    let _ = setup_key(m, "delete");
                    return None;
                }
                if code == KEY_DELETE && ui.lobby.field.is_none() {
                    if let iq_sgwplay::lobby::Focus::Found(i) = m.focus {
                        if i as i32 >= m.view().saved_from {
                            m.forget_saved(i);
                        }
                    }
                    return None;
                }
                if code == KEY_M && ctrl {
                    c.h.s.monitors = if c.h.s.monitors == 2 { 1 } else { 2 };
                    m.n_screens = c.h.s.monitors.max(1);
                    ui.save_settings(c);
                    return None;
                }
                if code == KEY_TAB {
                    let n = fields(m).len();
                    ui.lobby.field = if n == 0 { None } else { Some(ui.lobby.field.map_or(0, |i| (i + 1) % n)) };
                    return None;
                }
                let name = match code {
                    KEY_UP => "up",
                    KEY_DOWN => "down",
                    KEY_LEFT => "left",
                    KEY_RIGHT => "right",
                    KEY_SPACE => "a",
                    KEY_ENTER | KEY_KP_ENTER => "start",
                    KEY_ESCAPE if m.in_setup() => "back",
                    KEY_ESCAPE => "b",
                    _ => return None,
                };
                if m.in_setup() {
                    let (f, o) = setup_key(m, name);
                    if let Some(f) = f {
                        ui.lobby.field = fields(m).iter().position(|x| x.0 == f);
                    }
                    out = o;
                } else {
                    out = m.nav(name);
                }
            }
            _ => return None,
        }
    }
    Some(out)
}

fn accept(ui: &mut Ui, c: &mut Ctx) {
    let setup = ui.lobby.model.as_ref().is_some_and(|m| m.step().is_some());
    let plan: Option<Plan> = ui.lobby.model.as_mut().and_then(|m| m.accept().ok());
    let Some(mut plan) = plan else { return };
    if setup {
        if let Some(main) = plan.main_seat().map(|s| s.screen) {
            plan.share_screen = plan.here().iter().all(|s| s.screen == main);
        }
    }
    take_plan(ui, c, plan.clone());
    if setup {
        seat_players_here(ui, c, &plan);
    }
}

fn seat_players_here(ui: &mut Ui, c: &mut Ctx, plan: &Plan) {
    use iq_sgwplay::seats::KEYBOARD;
    let main = plan.here().into_iter().find(|s| !plan.name.is_empty() && s.name.trim() == plan.name && s.colour == plan.colour).or(plan.main_seat()).map(|s| s.index);
    let others: Vec<iq_sgwplay::seats::Seat> = match plan.mode.as_str() {
        "host" => plan.here().into_iter().filter(|s| Some(s.index) != main).cloned().collect(),
        "join" => plan.extra.clone(),
        _ => return,
    };
    for s in &others {
        let controls = if s.device == KEYBOARD { "keyboard" } else { "gamepad" };
        ui.lobby.added.push(vu_net::proto::HerePlayer { name: s.name.trim().to_string(), colour: s.colour.clone(), controls: controls.into() });
        ui.lobby.added_devs.push(s.device.clone());
    }
    if plan.mode == "join" {
        let pad = |d: &str| d.strip_prefix("pad").and_then(|n| n.parse::<i64>().ok());
        let mine = plan.here().into_iter().find(|s| !others.iter().any(|x| x.device == s.device)).and_then(|s| pad(&s.device));
        if let (Some(own), Some(x)) = (mine, others.first()) {
            if let Some(p) = pad(&x.device) {
                c.h.plan_pads = vec![own, p];
                c.h.plan_teams = vec![0, 0];
                c.h.plan_names = vec![plan.name.clone(), x.name.trim().to_string()];
                c.h.plan_colours = vec![plan.colour.clone(), x.colour.clone()];
            }
        }
    }
}

pub fn take_plan(ui: &mut Ui, c: &mut Ctx, plan: Plan) {
    forget_added(ui);
    if !plan.name.trim().is_empty() {
        c.h.s.net_name = plan.name.trim().to_string();
    } else if let Some(s) = plan.seats.iter().find(|s| s.kind == "here" && s.device == "keyboard") {
        if !s.name.is_empty() {
            c.h.s.net_name = s.name.clone();
        }
    }
    if plan.mode != "join" {
        c.h.apply_here_plan(&plan);
    }
    let host = plan.mode == "host";
    match plan.mode.as_str() {
        "host" if !hosting(ui) => ui.net_asks.push(NetAsk::Host),
        "join" => {
            c.h.s.net_address = plan.address.clone();
            ui.net_asks.push(NetAsk::Join);
        }
        _ => {}
    }
    ui.plan = Some(plan);
    ui.lobby.signed_in = true;
    ui.lobby.open = false;
    c.h.pad.paused = false;
    ui.save_settings(c);
    let what = ui.lobby.what.clone();
    if what.is_empty() {
        if host {
            open_waiting(ui, c);
        } else {
            ui.open_menu(c);
        }
        return;
    }
    ui.lobby.done = true;
    menu::choose(ui, c, &what);
    ui.lobby.done = false;
}

fn col(c: (u8, u8, u8)) -> Color {
    Color::srgb(c.0 as f32 / 255.0, c.1 as f32 / 255.0, c.2 as f32 / 255.0)
}

pub fn lobby_keys(kind: iq_pad::InputKind) -> &'static str {
    iq_pad::hints::pick(
        kind,
        "Arrows move, Left / Right change, Enter: go, Esc: back, Tab or a click: type a name or address, Delete: forget an address typed before",
        "D-pad: move, left / right: change, A: go, B: back",
    )
}

pub fn setup_keys(kind: iq_pad::InputKind, on: bool) -> &'static str {
    if on {
        iq_pad::hints::pick(
            kind,
            "Arrows move, Left / Right change, Space: press, Enter: Next, Delete: remove the framed row, Esc: back to Host or Join, Tab or a click: type a name",
            "D-pad: move, left / right: change, A: press, Start: Next, B: remove the framed row (your own: back to Host or Join)",
        )
    } else {
        iq_pad::hints::pick(
            kind,
            "Arrows move, Left / Right change, Enter: go, Esc: back to the players, Tab or a click: type an address or password",
            "D-pad: move, left / right: change, A: go, B: back to the players",
        )
    }
}

pub fn choose_keys(kind: iq_pad::InputKind) -> &'static str {
    iq_pad::hints::pick(kind, "Left / Right: Host or Join, Enter or a click: choose it, Esc: cancel", "D-pad: Host or Join, A: choose it, B: cancel")
}

fn draw_choose(cv: &mut Canvas, v: &iq_sgwplay::lobby::LobbyView, kind: iq_pad::InputKind) {
    let (x0, w) = (PANEL.0, 900.0);
    let ink = Color::srgb(0.12, 0.12, 0.12);
    let dim = Color::srgb(0.38, 0.38, 0.38);
    let grey = Color::srgb(0.5, 0.5, 0.5);
    let ring = Color::srgb(0.1, 0.4, 0.9);
    for (k, l) in two_lines(&v.head, w - 40.0, 16.0).iter().enumerate() {
        cv.fit(x0 + 20.0, 120.0 + k as f32 * 22.0, l, Align::Left, w - 40.0, 16.0, dim);
    }
    for (i, (b, label, words)) in [(HOST_BTN, "Host", &v.setup.host_words), (JOIN_BTN, "Join", &v.setup.join_words)].into_iter().enumerate() {
        let on = v.setup.choose_focus == i as i32;
        cv.rect(b.0, b.1, b.2, b.3, if on { Color::srgb(0.1, 0.4, 0.9) } else { Color::srgb(0.86, 0.89, 0.95) });
        cv.frame(b.0, b.1, b.2, b.3, if on { Color::srgb(0.02, 0.15, 0.45) } else { Color::srgb(0.55, 0.6, 0.7) }, if on { 4.0 } else { 1.0 });
        cv.fit(b.0, b.1 + b.3 * 0.5 + 16.0, label, Align::Center, b.2, 44.0, if on { Color::WHITE } else { ink });
        for (k, l) in two_lines(words, b.2, 16.0).iter().enumerate() {
            cv.fit(b.0, b.1 + b.3 + 34.0 + k as f32 * 22.0, l, Align::Center, b.2, 16.0, ink);
        }
    }
    let by = 40.0 + 820.0 - 140.0;
    if !v.trouble.is_empty() {
        cv.fit(x0 + 20.0, by, v.trouble.lines().next().unwrap_or(""), Align::Left, w - 40.0, 15.0, Color::srgb(0.7, 0.15, 0.12));
    }
    for (k, l) in two_lines(&v.hint, w - 40.0, 14.0).iter().enumerate() {
        cv.fit(x0 + 20.0, by + 22.0 + k as f32 * 18.0, l, Align::Left, w - 40.0, 14.0, grey);
    }
    cv.fit(x0 + 20.0, by + 60.0, &v.pad_seen, Align::Left, w - 40.0, 15.0, Color::srgb(0.69, 0.47, 0.0));
    cv.fit(x0 + 20.0, by + 80.0, choose_keys(kind), Align::Left, w - 40.0, 13.0, grey);
    let (bx, bty, bw, bh) = CANCEL_BTN;
    let on = v.buttons_focus && !v.ok_focus;
    cv.rect(bx, bty, bw, bh, Color::srgb(0.88, 0.88, 0.88));
    cv.frame(bx, bty, bw, bh, if on { ring } else { Color::srgb(0.6, 0.6, 0.6) }, if on { 3.0 } else { 1.0 });
    cv.fit(bx, bty + 24.0, "Cancel", Align::Center, bw, 16.0, ink);
}

pub fn draw(ui: &Ui, cv: &mut Canvas, kind: iq_pad::InputKind) {
    if ui.lobby.waiting {
        let mut v = room_view(ui);
        if v.add_open {
            v.add_name = ui.lobby.add_name.clone();
        }
        room::draw_room(cv, &v, ui.lobby.password.chars().count(), ui.lobby.add_typing && v.add_open);
        return;
    }
    let Some(m) = ui.lobby.model.as_ref() else { return };
    let v = m.view();
    let design = bevy::prelude::Vec2::new(1600.0, 900.0);
    cv.rect(0.0, 0.0, cv.size.x, cv.size.y, Color::srgba(0.0, 0.0, 0.0, 0.55));
    cv.fit_design(design);
    let (w, x0, y0) = (900.0, 350.0, 40.0);
    let ink = Color::srgb(0.12, 0.12, 0.12);
    let dim = Color::srgb(0.38, 0.38, 0.38);
    let ring = Color::srgb(0.1, 0.4, 0.9);
    let h = 820.0;
    cv.rect(x0, y0, w, h, Color::srgb(0.96, 0.96, 0.95));
    cv.frame(x0, y0, w, h, Color::srgb(0.55, 0.55, 0.55), 1.0);
    let mut y = y0 + 34.0;
    cv.fit(x0 + 20.0, y, &v.title, Align::Left, w - 40.0, 22.0, ink);
    if v.setup.choose {
        draw_choose(cv, &v, kind);
        return;
    }
    y += 28.0;
    if !net_step(&v) {
        cv.fit(x0 + 20.0, y, &v.head, Align::Left, w - 40.0, 14.0, dim);
    }
    let mut x = x0 + 20.0;
    let mut cy = chips_y(&v);
    for (i, (_, b)) in chips(&v).into_iter().enumerate() {
        let t = &v.modes[i];
        let (cx, tw) = (b.0, b.2);
        cy = b.1;
        cv.rect(cx, cy, tw, 34.0, if i == v.mode { Color::srgb(0.1, 0.4, 0.9) } else { Color::srgb(0.88, 0.88, 0.88) });
        cv.frame(cx, cy, tw, 34.0, if v.mode_focus && i == v.mode { ring } else { Color::srgb(0.6, 0.6, 0.6) }, if v.mode_focus && i == v.mode { 3.0 } else { 1.0 });
        cv.fit(cx, cy + 23.0, t, Align::Center, tw, 15.0, if i == v.mode { Color::WHITE } else { Color::srgb(0.12, 0.12, 0.12) });
        x = cx + tw + 8.0;
    }
    if !v.mode_words.is_empty() {
        cv.fit(x + 6.0, cy + 22.0, &v.mode_words, Align::Left, x0 + w - 20.0 - x - 6.0, 14.0, dim);
    }
    if net_step(&v) {
        cv.fit(x0 + 20.0, cy + 58.0, &v.setup.summary, Align::Left, w - 40.0, 15.0, ink);
    }
    y = y0 + 128.0;
    let edit = ui.lobby.field;
    let fs = fields(m);
    let editing = |f: Field| edit.is_some_and(|i| fs.get(i).is_some_and(|x| x.0 == f));
    let line = |cv: &mut Canvas, x: f32, y: f32, w: f32, text: &str, on: bool, ph: &str| {
        cv.rect(x, y, w, 30.0, Color::WHITE);
        cv.frame(x, y, w, 30.0, if on { ring } else { Color::srgb(0.6, 0.6, 0.6) }, if on { 2.0 } else { 1.0 });
        if text.is_empty() {
            cv.fit(x + 8.0, y + 21.0, ph, Align::Left, w - 16.0, 14.0, Color::srgb(0.6, 0.6, 0.6));
        } else {
            cv.fit(x + 8.0, y + 21.0, &format!("{text}{}", if on { "_" } else { "" }), Align::Left, w - 16.0, 16.0, ink);
        }
    };
    if v.setup.on {
        let typing_rows: Vec<bool> = m.setup_rows().iter().map(|r| r.1.is_some_and(|i| editing(Field::Name(i)))).collect();
        draw_setup(cv, &v, &typing_rows);
    } else if !v.join {
        for i in shown_rows(&v) {
            let r = &v.rows[i];
            cv.disc(bevy::prelude::Vec2::new(x0 + 29.0, y + 20.0), 9.0, col(r.colour));
            cv.fit(x0 + 46.0, y + 26.0, &r.seat, Align::Left, 96.0, 16.0, ink);
            let cx = x0 + 150.0;
            cv.rect(cx, y + 3.0, 300.0, 34.0, Color::srgb(0.9, 0.9, 0.9));
            cv.frame(cx, y + 3.0, 300.0, 34.0, if r.focus { ring } else { Color::srgb(0.6, 0.6, 0.6) }, if r.focus { 3.0 } else { 1.0 });
            cv.text(cx + 10.0, y + 26.0, -1.0, "◀", 14.0, dim, Align::Left);
            cv.text(cx + 280.0, y + 26.0, -1.0, "▶", 14.0, dim, Align::Left);
            cv.fit(cx + 28.0, y + 26.0, &r.who, Align::Center, 244.0, 16.0, ink);
            line(cv, x0 + 470.0, y + 5.0, 150.0, &r.name, editing(Field::Name(i)), if r.pcolours.is_empty() { "name" } else { "type a name" });
            cv.fit(x0 + 640.0, y + 26.0, &r.screen, Align::Left, if r.pcolours.is_empty() { 240.0 } else { 120.0 }, 14.0, dim);
            y += 44.0;
        }
        if v.host {
            if !v.layout_text.is_empty() {
                let cx = x0 + OTHERS_X;
                cv.rect(cx, y + 4.0, OTHERS_W, 34.0, Color::srgb(0.9, 0.9, 0.9));
                cv.frame(cx, y + 4.0, OTHERS_W, 34.0, if v.layout_focus { ring } else { Color::srgb(0.6, 0.6, 0.6) }, if v.layout_focus { 3.0 } else { 1.0 });
                cv.text(cx + 10.0, y + 27.0, -1.0, "◀", 14.0, dim, Align::Left);
                cv.text(cx + OTHERS_W - 22.0, y + 27.0, -1.0, "▶", 14.0, dim, Align::Left);
                cv.fit(cx + 36.0, y + 27.0, &v.layout_text, Align::Center, OTHERS_W - 72.0, 15.0, ink);
                y += 46.0;
            }
            y += 8.0;
            cv.rect(x0 + 20.0, y, w - 40.0, 168.0, Color::srgb(0.92, 0.94, 0.98));
            if v.tell == iq_sgwplay::lobby::OPEN_FIRST {
                for (k, l) in two_lines(&v.tell, w - 64.0, 16.0).iter().enumerate() {
                    cv.fit(x0 + 32.0, y + 30.0 + k as f32 * 26.0, l, Align::Left, w - 64.0, 16.0, Color::srgb(0.05, 0.28, 0.63));
                }
            } else {
                cv.text(x0 + 32.0, y + 24.0, -1.0, "Tell the others how to find this game:", 16.0, ink, Align::Left);
                let tell = if v.tell.is_empty() { v.addresses.clone() } else { v.tell.clone() };
                for (k, l) in tell.lines().take(3).enumerate() {
                    cv.fit(x0 + 32.0, y + 54.0 + k as f32 * 28.0, l, Align::Left, w - 64.0, 17.0, Color::srgb(0.05, 0.28, 0.63));
                }
            }
            cv.text(x0 + 32.0, y + 148.0, -1.0, "Port", 15.0, ink, Align::Left);
            line(cv, x0 + 76.0, y + 126.0, 90.0, &v.port, editing(Field::Port), "");
            cv.text(x0 + 190.0, y + 148.0, -1.0, "Password", 15.0, ink, Align::Left);
            let stars = "•".repeat(v.password.chars().count());
            line(cv, x0 + 270.0, y + 126.0, 300.0, &stars, editing(Field::HostPw), "none: anyone may join");
            y += 176.0;
        }
    } else {
        cv.text(x0 + 20.0, ROWS_Y + 6.0, -1.0, "Games on this local network, and addresses typed before:", 15.0, ink, Align::Left);
        let lh = LIST_N as f32 * LINE_H;
        cv.rect(x0 + 20.0, LIST_Y, w - 40.0, lh, Color::WHITE);
        cv.frame(x0 + 20.0, LIST_Y, w - 40.0, lh, Color::srgb(0.6, 0.6, 0.6), 1.0);
        for (i, g) in v.found.iter().take(LIST_N).enumerate() {
            let yy = LIST_Y + i as f32 * LINE_H;
            if i as i32 == v.found_sel {
                cv.rect(x0 + 21.0, yy + 1.0, w - 42.0, LINE_H, Color::srgb(0.75, 0.85, 1.0));
            }
            if i as i32 == v.found_focus {
                cv.frame(x0 + 21.0, yy + 1.0, w - 42.0, LINE_H, ring, 3.0);
            }
            let saved = i as i32 >= v.saved_from;
            cv.fit(x0 + 28.0, yy + 20.0, g, Align::Left, w - 56.0, 15.0, if saved { Color::srgb(0.25, 0.25, 0.3) } else { ink });
        }
        cv.text(x0 + 20.0, LIST_Y + lh + 18.0, -1.0, &v.seek_note, 14.0, Color::srgb(0.5, 0.5, 0.5), Align::Left);
        y = ADDR_Y;
        cv.text(x0 + 20.0, y + 21.0, ADDR_X - 30.0, "Or type the host's address", 15.0, ink, Align::Left);
        line(cv, x0 + ADDR_X, y, w - ADDR_X - 20.0, &v.address, editing(Field::Address), ADDRESS_HINT);
        y = JOIN_NAME_Y;
        if !v.setup.back {
            cv.text(x0 + 20.0, y + 21.0, 80.0, "Your name", 15.0, ink, Align::Left);
            line(cv, x0 + 100.0, y, 160.0, &v.join_name, editing(Field::JoinName), "type a name");
        }
        cv.text(x0 + 280.0, y + 21.0, -1.0, "Password", 15.0, ink, Align::Left);
        line(cv, x0 + 360.0, y, 300.0, &"•".repeat(v.join_password.chars().count()), editing(Field::JoinPw), "if the host set one");
        y += 44.0;
        for (i, r) in v.extras.iter().enumerate().filter(|(_, r)| r.pad) {
            let _ = i;
            cv.fit(x0 + 20.0, y + 24.0, &r.seat, Align::Left, 118.0, 15.0, ink);
            cv.fit(x0 + 150.0, y + 24.0, &r.who, Align::Left, 300.0, 15.0, if r.focus { ring } else { ink });
            y += 36.0;
        }
    }
    draw_swatches(cv, &v);
    let set = v.setup.on || v.setup.back;
    let grey = Color::srgb(0.5, 0.5, 0.5);
    if set {
        let by = y0 + h - 140.0;
        if let Some(n) = &ui.net {
            draw_net(cv, n, x0 + 20.0, by - 112.0, w - 40.0);
        }
        if !v.trouble.is_empty() {
            cv.fit(x0 + 20.0, by, v.trouble.lines().next().unwrap_or(""), Align::Left, w - 40.0, 15.0, Color::srgb(0.7, 0.15, 0.12));
        }
        for (k, l) in two_lines(&v.hint, w - 40.0, 14.0).iter().enumerate() {
            cv.fit(x0 + 20.0, by + 22.0 + k as f32 * 18.0, l, Align::Left, w - 40.0, 14.0, grey);
        }
        cv.fit(x0 + 20.0, by + 60.0, &v.pad_seen, Align::Left, w - 40.0, 15.0, Color::srgb(0.69, 0.47, 0.0));
        cv.fit(x0 + 20.0, by + 80.0, setup_keys(kind, v.setup.on), Align::Left, w - 40.0, 13.0, grey);
        if v.setup.back {
            let (bx, bty, bw, bh) = BACK_BTN;
            cv.rect(bx, bty, bw, bh, Color::srgb(0.88, 0.88, 0.88));
            cv.frame(bx, bty, bw, bh, Color::srgb(0.6, 0.6, 0.6), 1.0);
            cv.fit(bx, bty + 24.0, "Back", Align::Center, bw, 16.0, ink);
        }
    } else {
        let by = y0 + h - 130.0;
        if let Some(n) = &ui.net {
            draw_net(cv, n, x0 + 20.0, by - 112.0, w - 40.0);
        }
        if !v.trouble.is_empty() {
            cv.fit(x0 + 20.0, by, v.trouble.lines().next().unwrap_or(""), Align::Left, w - 40.0, 15.0, Color::srgb(0.7, 0.15, 0.12));
        }
        cv.fit(x0 + 20.0, by + 26.0, &v.hint, Align::Left, w - 40.0, 14.0, grey);
        cv.fit(x0 + 20.0, by + 50.0, &v.pad_seen, Align::Left, w - 40.0, 15.0, Color::srgb(0.69, 0.47, 0.0));
        cv.fit(x0 + 20.0, by + 72.0, lobby_keys(kind), Align::Left, w - 40.0, 13.0, grey);
    }
    let (bx, by, bw) = (OK_BTN.0, OK_BTN.1, OK_BTN.2);
    if !v.ok_text.is_empty() {
        cv.rect(bx, by, bw, 36.0, if v.ok_enabled { Color::srgb(0.1, 0.4, 0.9) } else { Color::srgb(0.7, 0.7, 0.7) });
        if v.ok_focus {
            cv.frame(bx, by, bw, 36.0, ring, 3.0);
        }
        cv.fit(bx + 6.0, by + 24.0, &v.ok_text, Align::Center, bw - 12.0, 16.0, Color::WHITE);
    }
    let bx = CANCEL_BTN.0 - 120.0;
    cv.rect(bx + 120.0, by, 100.0, 36.0, Color::srgb(0.88, 0.88, 0.88));
    cv.frame(bx + 120.0, by, 100.0, 36.0, if v.buttons_focus && !v.ok_focus { ring } else { Color::srgb(0.6, 0.6, 0.6) }, if v.buttons_focus && !v.ok_focus { 3.0 } else { 1.0 });
    cv.fit(bx + 120.0, by + 24.0, "Cancel", Align::Center, 100.0, 16.0, ink);
    if v.board.open {
        draw_board(cv, &v.board);
    }
}

fn two_lines(s: &str, w: f32, size: f32) -> Vec<String> {
    if super::canvas::measure(s, size) <= w {
        return vec![s.to_string()];
    }
    let mid = s.len() / 2;
    let cut = s.char_indices().filter(|(_, ch)| *ch == ' ').map(|(i, _)| i).min_by_key(|i| i.abs_diff(mid));
    match cut {
        Some(i) => vec![s[..i].to_string(), s[i + 1..].to_string()],
        None => vec![s.to_string()],
    }
}

fn draw_setup(cv: &mut Canvas, v: &iq_sgwplay::lobby::LobbyView, typing_rows: &[bool]) {
    let x0 = PANEL.0;
    let ink = Color::srgb(0.12, 0.12, 0.12);
    let dim = Color::srgb(0.38, 0.38, 0.38);
    let grey = Color::srgb(0.6, 0.6, 0.6);
    let ring = Color::srgb(0.1, 0.4, 0.9);
    let l = setup_layout(v);
    let chooser = |cv: &mut Canvas, b: Bx, text: &str, on: bool| {
        cv.rect(b.0, b.1, b.2, b.3, Color::srgb(0.9, 0.9, 0.9));
        cv.frame(b.0, b.1, b.2, b.3, if on { ring } else { grey }, if on { 3.0 } else { 1.0 });
        cv.text(b.0 + 10.0, b.1 + 23.0, -1.0, "◀", 14.0, dim, Align::Left);
        cv.text(b.0 + b.2 - 22.0, b.1 + 23.0, -1.0, "▶", 14.0, dim, Align::Left);
        cv.fit(b.0 + 30.0, b.1 + 23.0, text, Align::Center, b.2 - 60.0, 15.0, ink);
    };
    for (k, (r, b)) in v.setup.rows.iter().zip(l.rows.iter()).enumerate() {
        let y = b.y;
        if r.focus {
            cv.rect(x0 + 10.0, y, 820.0, 40.0, Color::srgb(0.88, 0.93, 1.0));
        }
        cv.fit(x0 + 20.0, y + 26.0, &r.label, Align::Left, 90.0, 16.0, ink);
        if let Some(n) = b.name {
            let typing = !r.typing.is_empty();
            let on = typing || typing_rows.get(k).copied().unwrap_or(false);
            cv.rect(n.0, n.1, n.2, n.3, Color::WHITE);
            cv.frame(n.0, n.1, n.2, n.3, if on { ring } else { grey }, if on { 2.0 } else { 1.0 });
            let text = if typing { r.typing.clone() } else if on { format!("{}_", r.name) } else { r.name.clone() };
            if text.is_empty() {
                cv.fit(n.0 + 8.0, n.1 + 21.0, "type a name", Align::Left, n.2 - 16.0, 14.0, grey);
            } else {
                cv.fit(n.0 + 8.0, n.1 + 21.0, &text, Align::Left, n.2 - 16.0, 16.0, ink);
            }
        }
        if let Some(d) = b.device {
            chooser(cv, d, &r.device, r.focus);
        }
        if let Some(s) = b.screen {
            chooser(cv, s, &r.screen, false);
        }
        if let Some(c) = b.count {
            chooser(cv, c, &r.count, r.focus);
            cv.fit(c.0 + c.2 + 12.0, y + 26.0, "on the local network or over Tailscale", Align::Left, 480.0, 15.0, dim);
        }
        if let Some(x) = b.remove {
            cv.rect(x.0, x.1, x.2, x.3, Color::srgb(0.93, 0.88, 0.88));
            cv.frame(x.0, x.1, x.2, x.3, if r.remove_focus { ring } else { grey }, if r.remove_focus { 3.0 } else { 1.0 });
            cv.fit(x.0, x.1 + 22.0, "Remove", Align::Center, x.2, 15.0, Color::srgb(0.6, 0.15, 0.12));
        }
    }
    for (b, t, f) in [(l.add_here, &v.setup.add_here, 0), (l.add_net, &v.setup.add_net, 1), (l.undo, &v.setup.undo, 2)] {
        if let Some(b) = b {
            let on = v.setup.add_focus == f;
            cv.rect(b.0, b.1, b.2, b.3, Color::srgb(0.88, 0.92, 0.88));
            cv.frame(b.0, b.1, b.2, b.3, if on { ring } else { grey }, if on { 3.0 } else { 1.0 });
            cv.fit(b.0, b.1 + 23.0, t, Align::Center, b.2, 15.0, ink);
        }
    }
    if l.hint_y > 0.0 {
        cv.fit(x0 + 20.0, l.hint_y, &v.setup.add_here_hint, Align::Left, 860.0, 14.0, dim);
    }
    cv.fit(x0 + 20.0, l.note_y, &v.setup.note, Align::Left, 860.0, 14.0, dim);
}

fn draw_board(cv: &mut Canvas, b: &iq_sgwplay::lobby::BoardView) {
    let ink = Color::srgb(0.12, 0.12, 0.12);
    let ring = Color::srgb(0.1, 0.4, 0.9);
    let (px, py, pw, ph) = BOARD;
    cv.rect(px, py, pw, ph, Color::srgb(0.98, 0.98, 0.97));
    cv.frame(px, py, pw, ph, ring, 2.0);
    cv.fit(px + 20.0, py + 26.0, &b.title, Align::Left, pw - 40.0, 16.0, ink);
    cv.fit(px + 20.0, py + 54.0, &b.text, Align::Left, pw - 40.0, 18.0, ink);
    for (i, k) in board_keys(b.labels.len()).into_iter().enumerate() {
        let sel = i as i32 == b.sel;
        cv.rect(k.0, k.1, k.2, k.3, if sel { Color::srgb(0.75, 0.85, 1.0) } else { Color::WHITE });
        cv.frame(k.0, k.1, k.2, k.3, if sel { ring } else { Color::srgb(0.6, 0.6, 0.6) }, if sel { 3.0 } else { 1.0 });
        cv.fit(k.0, k.1 + 27.0, &b.labels[i], Align::Center, k.2, 16.0, ink);
    }
    cv.fit(px + 20.0, py + ph - 12.0, &b.hint, Align::Left, pw - 40.0, 13.0, Color::srgb(0.5, 0.5, 0.5));
}

fn draw_net(cv: &mut Canvas, n: &crate::netplay::NetStatus, x: f32, y: f32, w: f32) {
    use crate::netplay::{NetPhase, NetRole};
    let ink = Color::srgb(0.12, 0.12, 0.12);
    cv.rect(x - 8.0, y - 20.0, w + 16.0, 104.0, Color::srgb(0.9, 0.93, 0.98));
    let bad = n.error.is_some() || matches!(n.phase, NetPhase::Failed | NetPhase::Lost);
    let line = if n.line.is_empty() { n.error.clone().unwrap_or_default() } else { n.line.clone() };
    cv.fit(x, y, &line, Align::Left, w, 15.0, if bad { Color::srgb(0.7, 0.15, 0.12) } else { ink });
    if n.role == Some(NetRole::Host) && !bad {
        let lines = iq_sgwplay::browser::share_lines(&super::room::host_addresses(n, None), None, "");
        let at = if lines.is_empty() { "this computer's address".to_string() } else { lines.join("   ") };
        cv.fit(x, y + 28.0, &format!("Join {}'s game: {}   (port {})", n.my_name, at, n.port), Align::Left, w, 20.0, Color::srgb(0.05, 0.28, 0.63));
    }
    let places: Vec<String> = n.places.iter().map(|p| format!("{}: {}", p.label, p.who.clone().unwrap_or_else(|| if p.open { "open".into() } else { "the computer".into() }))).collect();
    if !places.is_empty() {
        cv.fit(x, y + 52.0, &places.join("     "), Align::Left, w, 15.0, ink);
    }
    let names: Vec<String> = n.players.iter().map(|p| format!("{}{}", p.name, if p.you { " (you)" } else { "" })).collect();
    if !names.is_empty() {
        cv.fit(x, y + 72.0, &format!("Here: {}", names.join(", ")), Align::Left, w, 14.0, Color::srgb(0.38, 0.38, 0.38));
    }
}

#[cfg(test)]
pub(crate) static TEST_HOME_LOCK: std::sync::Mutex<()> = std::sync::Mutex::new(());

#[cfg(test)]
mod tests {
    use super::*;
    use crate::input::{Dev, RawEv};
    use crate::bindings::PadEvent;
    use iq_sgwplay::seats::Seat;

    fn ui_ctx(tag: &str) -> (Ui, Human, crate::sim::Sim, crate::camera::CameraRig) {
        let cfg = crate::args::init(true);
        let dir = std::env::temp_dir().join(format!("vu_lobby_{}_{tag}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let mut ui = Ui::new(dir);
        ui.size = bevy::prelude::Vec2::new(1600.0, 900.0);
        let mut h = Human::new(cfg);
        h.devices.push(Dev { id: 0, name: "Xbox 360 Controller".into(), raw: Default::default(), entity: None });
        h.persist = false;
        (ui, h, crate::sim::build_sim(1), crate::camera::CameraRig::default())
    }

    fn texts(ui: &Ui) -> Vec<String> {
        let mut cv = Canvas::new(ui.size);
        draw(ui, &mut cv, iq_pad::InputKind::KeyboardMouse);
        room::row_texts(&cv)
    }

    #[test]
    fn join_and_host_screens_and_no_player_here_in_them() {
        std::env::set_var("SGW_TAILSCALE_STATUS", "none");
        let (mut ui, mut h, mut sim, mut cam) = ui_ctx("hostjoin");
        let mut c = Ctx { h: &mut h, sim: &mut sim, cam: &mut cam };
        open(&mut ui, &mut c, "");
        let none_here = |t: &[String]| t.iter().all(|s| !s.contains("Add another player") && !s.contains("this PC") && !s.contains("More player") && !s.contains("LAN"));
        {
            let m = ui.lobby.model.as_mut().unwrap();
            m.without_setup();
            m.set_mode_key("join");
            m.set_address("");
            m.saved = vec!["my-desk".into(), "100.101.102.103:47071".into()];
            let g = iq_sgwplay::browser::FoundGame { address: "192.168.1.20".into(), port: 47070, game: "ultimate".into(), name: "Ann".into(), title: "Ultimate".into(), joined: Some(1), free: Some(3), seen: std::time::Instant::now(), colours: vec![], release: None, locked: true };
            m.set_found(vec![g]);
            let v = m.view();
            assert_eq!(v.modes, ["Join", "Host"]);
            assert_eq!(v.saved_from, 1);
        }
        let t = texts(&ui);
        assert!(t.iter().any(|s| s == "Join") && t.iter().any(|s| s == "Host"), "{t:?}");
        assert!(t.iter().any(|s| s.starts_with("Join: pick a game from the list, or type the host's address")), "{t:?}");
        assert!(t.iter().any(|s| s == "Games on this local network, and addresses typed before:"));
        assert!(t.iter().any(|s| s.starts_with("Ultimate · hosted by Ann") && s.contains("needs a password")), "{t:?}");
        assert!(t.iter().any(|s| s == "my-desk   (typed before)") && t.iter().any(|s| s == "100.101.102.103:47071   (typed before)"), "{t:?}");
        assert!(t.iter().any(|s| s == "Or type the host's address") && t.iter().any(|s| s == ADDRESS_HINT), "{t:?}");
        assert!(none_here(&t), "{t:?}");
        let k = ui.size / crate::canvas::ui_scale(ui.size).max(0.1);
        let kk = (k.x / 1600.0).min(k.y / 900.0);
        let ofs = (k - bevy::prelude::Vec2::new(1600.0, 900.0) * kk) * 0.5;
        let at = |x: f32, y: f32| (ofs.x + x * kk, ofs.y + y * kk);
        let (x, y) = at(PANEL.0 + 100.0, LIST_Y + 2.0 * LINE_H + 10.0);
        input(&mut ui, &mut c, MenuEv::Click { x, y, right: false });
        assert_eq!(ui.lobby.model.as_ref().unwrap().plan.address, "100.101.102.103:47071");
        let (x, y) = at(PANEL.0 + ADDR_X + 40.0, ADDR_Y + 15.0);
        input(&mut ui, &mut c, MenuEv::Click { x, y, right: false });
        assert_eq!(fields(ui.lobby.model.as_ref().unwrap()).get(ui.lobby.field.unwrap()).map(|f| f.0), Some(Field::Address));
        set_field(ui.lobby.model.as_mut().unwrap(), Field::Address, "");
        input(&mut ui, &mut c, MenuEv::Text("my-desk".into()));
        assert_eq!(ui.lobby.model.as_ref().unwrap().plan.address, "my-desk");
        ui.lobby.field = None;
        {
            let m = ui.lobby.model.as_mut().unwrap();
            m.set_mode_key("host");
            m.addresses = vec![("192.168.1.20".into(), "local network".into())];
            m.tailscale = Some(iq_sgwplay::tailscale::SelfInfo { host: "my-desk".into(), dns: String::new(), addr: "100.101.102.103".into() });
        }
        let t = texts(&ui);
        assert!(t.iter().any(|s| s.starts_with("Host: you choose your seat")), "{t:?}");
        assert!(t.iter().any(|s| s.starts_with("Other players who may join:")), "{t:?}");
        assert_eq!(ui.lobby.model.as_ref().unwrap().view().tell, iq_sgwplay::lobby::OPEN_FIRST);
        assert!(t.join(" ").contains(iq_sgwplay::lobby::OPEN_FIRST), "{t:?}");
        assert!(t.iter().all(|s| s != "Tell the others how to find this game:" && !s.contains("192.168.1.20") && !s.contains("100.101.102.103")), "{t:?}");
        assert!(none_here(&t), "{t:?}");
        ui.lobby.open = false;
        open(&mut ui, &mut c, "pickup");
        let v = ui.lobby.model.as_ref().unwrap().view();
        assert!(v.solo && v.modes.is_empty(), "{:?}", v.modes);
        assert!(none_here(&texts(&ui)));
    }

    #[test]
    fn waiting_head_says_local_network() {
        let st = crate::netplay::NetStatus { role: Some(crate::netplay::NetRole::Host), port: 47100, addresses: vec!["192.168.1.5".into()], ..Default::default() };
        let v = room::new_room(&st).view();
        for s in [&v.head, &v.addresses] {
            assert!(s.contains("local network") && !s.contains("LAN"), "{s}");
        }
    }

    fn model(c: &Ctx, plan: Plan) -> LobbyModel {
        LobbyModel::new(rules(), Some(plan), "Tester", pad_list(c), 1).with_colours(colours())
    }

    #[test]
    fn the_games_own_dialog_gives_keyboard_and_pad_a_player_each() {
        let (mut ui, mut h, mut sim, mut cam) = ui_ctx("u2");
        h.s.local_groups = 0;
        let mut c = Ctx { h: &mut h, sim: &mut sim, cam: &mut cam };
        let mut seats = vec![Seat::with(0, "here", "keyboard", 0), Seat::new(1)];
        seats[0].name = "light".into();
        seats[0].colour = "orange".into();
        let mut m = model(&c, Plan::new("ultimate", "local", seats));
        assert_eq!(m.pad_pressed("pad0", "a", false), Outcome::None);
        assert_eq!(m.plan.seats[1].kind, "here");
        assert_eq!(m.plan.seats[1].device, "pad0", "the dialog names the window's pad 0 \"pad0\" (not the suite's gilrs:0)");
        assert!(!m.ok_enabled(), "PO 12-11: the pad's player has no name or colour yet");
        m.set_name(1, "dark");
        m.set_colour(1, 1);
        assert!(m.ok_enabled(), "{:?}", m.trouble);
        let plan = m.plan.clone();
        ui.lobby.model = Some(m);
        take_plan(&mut ui, &mut c, plan);
        let h = &mut *c.h;
        assert!(h.kb_own_seat(), "keyboard and pad are two seats");
        assert!(h.keyboard);
        assert!(h.pick.local, "two here: the pick, as main.gd `_net_local_on`");
        h.pick_sync();
        let hs: Vec<(&str, &str, Option<i64>)> = h.pick.humans.iter().map(|x| (x.src, x.lead, x.team)).collect();
        assert_eq!(hs, vec![("keys", "keys", None), ("pad1", "pad1", None)], "two players, no grouping, no team from the lobby (PO 12-11)");
        assert_ne!(h.pick.gp_index(0), h.pick.gp_index(1), "each drives its own gamepad state");
        let key = RawEv::Key { code: crate::input::kc::ENTER, pressed: true, echo: false, ctrl: false, shift: false, alt: false };
        let btn = RawEv::Pad(PadEvent::Button { device: 0, index: 0, pressed: true });
        assert_eq!(h.pick_human_of(&key), Some(0));
        assert_eq!(h.pick_human_of(&btn), Some(1));
        h.note_device(&btn);
        assert!(!h.pad_live, "the pad's press leaves the keys with the keyboard's player");
        let mut p2 = Plan::new("ultimate", "local", vec![Seat::with(0, "here", "pad0", 0), Seat::with(1, "here", "pad1", 0)]);
        p2.name = "x".into();
        h.devices.push(Dev { id: 1, name: "Pad B".into(), raw: Default::default(), entity: None });
        h.apply_here_plan(&p2);
        h.pick_sync();
        assert_eq!(h.pick.humans.iter().map(|x| (x.src, x.lead)).collect::<Vec<_>>(), vec![("pad1", "pad1"), ("pad2", "pad2")]);
        let mut solo = Plan::new("ultimate", "local", vec![Seat::with(0, "here", "pad0", 0), Seat::new(1)]);
        solo.name = "x".into();
        h.devices.pop();
        h.apply_here_plan(&solo);
        assert!(!h.plan_several_here());
        h.pick_sync();
        assert_eq!(h.pick.humans.iter().map(|x| (x.src, x.lead)).collect::<Vec<_>>(), vec![("pad1", "pad1"), ("keys", "pad1")]);
    }

    #[test]
    fn a_player_alone_is_asked_for_a_name_and_colour_once() {
        let _g = home_with(false);
        let (mut ui, mut h, mut sim, mut cam) = ui_ctx("alone");
        h.devices.clear();
        h.keyboard = true;
        let mut c = Ctx { h: &mut h, sim: &mut sim, cam: &mut cam };
        assert!(c.h.pad_device() < 0, "no pad plugged in");
        c.h.persist = true;
        assert!(wanted(&ui, &c), "alone with the keyboard: asked too");
        menu::choose(&mut ui, &mut c, "pickup");
        c.h.persist = false;
        assert!(ui.lobby.open && ui.lobby.what == "pickup", "Pickup opened the dialog first");
        assert!(!c.sim.m.pickup, "no game before the dialog's Start");
        {
            let m = ui.lobby.model.as_mut().unwrap();
            assert!(m.rules.names_required);
            assert!(!m.ok_enabled(), "{:?}", m.trouble);
        }
        let mut seats = vec![Seat::with(0, "here", "keyboard", 0), Seat::new(1)];
        seats[0].name = "Ann".into();
        seats[0].colour = "sky".into();
        take_plan(&mut ui, &mut c, Plan::new("ultimate", "local", seats));
        assert!(!ui.lobby.open && ui.lobby.signed_in);
        assert!(c.sim.m.pickup, "the pickup started");
        let tags = crate::labels::window_tags(c.h, None, &c.sim.m, 0, false);
        assert_eq!(tags.iter().map(|t| (t.name.as_str(), t.colour.as_str())).collect::<Vec<_>>(), vec![("Ann", "sky")]);
        let sky = iq_sgwplay::seats::colour_rgb("sky").unwrap();
        c.h.pick.on = false;
        c.h.pick_sync();
        assert!(c.h.pick.humans.iter().all(|p| p.colour == "sky"), "{:?}", c.h.pick.humans.iter().map(|p| (p.src, p.colour.clone())).collect::<Vec<_>>());
        assert!(!c.sim.m.multi(), "one player: no seats");
        if c.sim.m.human_team < 0 {
            c.sim.m.human_team = 0;
        }
        let t = c.sim.m.human_team;
        let p = c.sim.m.teams[t as usize].iter().copied().find(|&q| !c.sim.m.pl[q].benched).unwrap();
        c.sim.m.offence = 1 - t;
        c.sim.m.human = Some(p);
        assert_eq!(crate::pick::feet_marks(c.h, &mut c.sim.m), vec![(p, sky)], "the ring in her colour at her player's feet");
        c.h.devices.push(Dev { id: 0, name: "Xbox 360 Controller".into(), raw: Default::default(), entity: None });
        c.h.pick_sync();
        let hs: Vec<(&str, &str, &str)> = c.h.pick.humans.iter().map(|p| (p.src, p.lead, p.colour.as_str())).collect();
        assert_eq!(hs, vec![("pad1", "pad1", "sky"), ("keys", "pad1", "sky")], "the pad is hers too");
        assert_eq!(c.h.pick.humans[0].name, "Ann", "her name, said once");
        c.h.persist = true;
        assert!(!wanted(&ui, &c));
        c.h.persist = false;
    }

    fn hosting_status(joined: &[&str]) -> crate::netplay::NetStatus {
        let mut st = crate::netplay::NetStatus { role: Some(crate::netplay::NetRole::Host), my_name: "m".into(), port: 47070, ..Default::default() };
        let row = |n: u8, name: &str, host: bool| crate::netplay::PlayerRow { n, name: name.into(), seat: if host { 0 } else { n as i8 }, you: host, host, rtt_ms: 0.0, controls: String::new(), colour: String::new(), ready: false };
        st.players.push(row(0, "m", true));
        for (k, j) in joined.iter().enumerate() {
            st.players.push(row(k as u8 + 1, j, false));
        }
        st
    }

    #[test]
    fn hosting_keeps_the_plan_and_locks_joined_seats() {
        let (mut ui, mut h, mut sim, mut cam) = ui_ctx("lock");
        let mut c = Ctx { h: &mut h, sim: &mut sim, cam: &mut cam };
        let mut p = Plan::new("ultimate", "host", vec![Seat::with(0, "here", "gilrs:0", 0), Seat::with(1, "net", "", 0)]);
        p.name = "m".into();
        p.seats[0].name = "m".into();
        p.seats[0].colour = "pink".into();
        p.port = 47070;
        ui.plan = Some(p);
        ui.net = Some(hosting_status(&["user"]));
        open(&mut ui, &mut c, "");
        {
            let m = ui.lobby.model.as_ref().unwrap();
            assert_eq!(m.mode_key(), "host");
            assert_eq!((m.plan.seats[0].kind.as_str(), m.plan.seats[0].device.as_str()), ("here", "pad0"), "the suite's pad as the dialog's");
            assert_eq!(m.plan.seats[1].kind, "net");
            assert!(m.ok_enabled(), "{:?}", m.trouble);
        }
        assert_eq!(locked_seats(&ui), vec![1]);
        ui.lobby.model.as_mut().unwrap().focus = iq_sgwplay::lobby::Focus::Who(1);
        for ev in [MenuEv::Key { code: KEY_LEFT, ctrl: false, shift: false, alt: false }, MenuEv::Key { code: KEY_RIGHT, ctrl: false, shift: false, alt: false }, MenuEv::Key { code: KEY_SPACE, ctrl: false, shift: false, alt: false }] {
            input(&mut ui, &mut c, ev);
            assert_eq!(ui.lobby.model.as_ref().unwrap().plan.seats[1].kind, "net", "the joined seat is locked");
        }
        ui.net = Some(hosting_status(&[]));
        assert!(locked_seats(&ui).is_empty());
        open_waiting(&mut ui, &mut c);
        room_tick(&mut ui, &mut c);
        assert!(ui.lobby.room.as_ref().is_some_and(|r| r.is_host));
        let l = room::layout(&room_view(&ui));
        let at = |b: room::Bx| {
            let k = ui.size / crate::canvas::ui_scale(ui.size).max(0.1);
            let w = room::to_window(k, b);
            (w.0 + 6.0, w.1 + 6.0)
        };
        let find = |w: room::Button| l.buttons.iter().find(|b| b.0 == w).unwrap().1;
        let (sx, sy) = at(find(room::Button::Start));
        let (cx, cy) = at(find(room::Button::Leave));
        assert_eq!(click_button(&ui, sx, sy), Some(true));
        assert_eq!(click_button(&ui, cx, cy), Some(false));
        assert_eq!(click_button(&ui, 20.0, 20.0), None);
        input(&mut ui, &mut c, MenuEv::Key { code: KEY_ENTER, ctrl: false, shift: false, alt: false });
        assert!(ui.lobby.open && ui.lobby.room.as_ref().unwrap().view().error.starts_with("Nobody has joined yet"));
        ui.lobby.waiting = false;
        assert_eq!(click_button(&ui, OK_BTN.0 + 50.0, OK_BTN.1 + 18.0), Some(true), "the form's Host / OK answers a click");
    }

    #[test]
    fn a_hosted_game_starts_with_the_breakaway_unless_the_host_chose_another() {
        let _g = home_with(false);
        assert_eq!(crate::settings::Settings::default().net_game, "p_breakaway", "a fresh install");
        assert_eq!(crate::settings::net_game_or_default("bogus"), "p_breakaway");
        let (mut ui, mut h, mut sim, mut cam) = ui_ctx("netgame");
        let mut c = Ctx { h: &mut h, sim: &mut sim, cam: &mut cam };
        assert_eq!(c.h.s.net_game, "p_breakaway");
        ui.net = Some(hosting_status(&["guest"]));
        open_waiting(&mut ui, &mut c);
        room_tick(&mut ui, &mut c);
        let task = |ui: &Ui| ui.lobby.room.as_ref().unwrap().view();
        assert_eq!((task(&ui).task.as_str(), task(&ui).task_detail.as_str(), task(&ui).task_hint.as_str()), ("Task: Breakaway practice", "The breakaway practice (three on three)", room::task_hint(c.h.hint_kind()).as_str()), "the host's own controller only (PO 12-17)");
        assert_eq!(ui.lobby.room.as_ref().unwrap().settings.last().map(String::as_str), Some(room::AFTER_START));
        input(&mut ui, &mut c, MenuEv::Key { code: KEY_TAB, ctrl: false, shift: false, alt: false });
        assert_eq!(c.h.s.net_game, "match");
        room_tick(&mut ui, &mut c);
        assert_eq!(task(&ui).task, "Task: Full match");
        input(&mut ui, &mut c, MenuEv::Btn { index: jb::Y, dev: 0 });
        assert_eq!(c.h.s.net_game, "pickup");
        input(&mut ui, &mut c, MenuEv::Key { code: KEY_TAB, ctrl: false, shift: false, alt: false });
        assert_eq!(c.h.s.net_game, "p_offence");
        room_tick(&mut ui, &mut c);
        assert_eq!(task(&ui).task, "Task: Offence drill");
        input(&mut ui, &mut c, MenuEv::Key { code: KEY_TAB, ctrl: false, shift: false, alt: false });
        assert_eq!(c.h.s.net_game, "p_breakaway");
        start_match(&mut ui, &mut c);
        assert_eq!(c.sim.m.practice, "breakaway", "the breakaway starts");
        assert!(ui.net_start == Some(false), "the joined computers start with it (not for one player)");
        let mut cf = crate::settings::ConfigFile::default();
        cf.set("net", "game", crate::settings::V::Str("match".into()));
        let saved = crate::settings::Settings::from_config(&cf, true);
        assert_eq!(saved.net_game, "match", "the saved choice is read back");
        c.h.s.net_game = saved.net_game;
        ui.net_start = None;
        start_match(&mut ui, &mut c);
        assert!(c.sim.m.practice.is_empty() && !c.sim.m.pickup, "the host's own choice: the full match");
        c.h.s.net_game = "p_breakaway".into();
        menu::labels(&mut ui, &mut c);
        assert_eq!(ui.menu.labels.get("net_game").map(String::as_str), Some("the breakaway practice (three on three)"));
        assert!(menu::SETTINGS.iter().any(|r| r.0 == "net_game"), "PO 12-17: in Settings (the Play online page is gone)");
    }

    #[test]
    fn start_waits_for_every_players_name_and_colour() {
        assert!(rules().names_required);
        let (mut ui, mut h, mut sim, mut cam) = ui_ctx("names");
        let mut c = Ctx { h: &mut h, sim: &mut sim, cam: &mut cam };
        let seats = vec![Seat::with(0, "here", "keyboard", 0), Seat::with(1, "here", "pad0", 0)];
        ui.lobby.model = Some(model(&c, Plan::new("ultimate", "local", seats)));
        ui.lobby.open = true;
        let ok = |ui: &Ui| ui.lobby.model.as_ref().unwrap().ok_enabled();
        let trouble = |ui: &Ui| ui.lobby.model.as_ref().unwrap().trouble.join(" | ");
        assert!(!ok(&ui), "no names, no colours: no Start");
        assert!(trouble(&ui).contains("Type a name"), "{}", trouble(&ui));
        let (nx, ny) = (PANEL.0 + 470.0 + 20.0, ROWS_Y + 15.0);
        input(&mut ui, &mut c, MenuEv::Click { x: nx, y: ny, right: false });
        assert_eq!(ui.lobby.field, Some(0), "the click types into Light team's name");
        input(&mut ui, &mut c, MenuEv::Text("Ann".into()));
        ui.lobby.field = Some(1);
        input(&mut ui, &mut c, MenuEv::Text("ann ".into()));
        ui.lobby.field = None;
        assert!(trouble(&ui).contains("both called"), "two the same: {}", trouble(&ui));
        ui.lobby.model.as_mut().unwrap().set_name(1, "Bob");
        assert!(!ok(&ui), "names, but no colours");
        assert!(trouble(&ui).contains("Click a colour"), "{}", trouble(&ui));
        ui.lobby.model.as_mut().unwrap().focus = iq_sgwplay::lobby::Focus::Who(0);
        input(&mut ui, &mut c, MenuEv::Key { code: KEY_C, ctrl: false, shift: false, alt: false });
        assert_eq!(ui.lobby.model.as_ref().unwrap().plan.seats[0].colour, "orange");
        let v = ui.lobby.model.as_ref().unwrap().view();
        assert_eq!(v.rows[1].pcolours.chars().next(), Some('t'));
        let spot = |ui: &Ui, seat: usize, k: usize| swatches(&ui.lobby.model.as_ref().unwrap().view()).into_iter().find(|s| s.0 == Swatch::Seat(seat) && s.1 == k).map(|s| (s.2, s.3)).unwrap();
        let (x, y) = spot(&ui, 1, 0);
        input(&mut ui, &mut c, MenuEv::Click { x, y, right: false });
        assert_eq!(ui.lobby.model.as_ref().unwrap().plan.seats[1].colour, "", "a taken colour is not offered");
        assert!(!ok(&ui));
        let (x, y) = spot(&ui, 1, 3);
        input(&mut ui, &mut c, MenuEv::Click { x, y, right: false });
        assert_eq!(ui.lobby.model.as_ref().unwrap().plan.seats[1].colour, "violet");
        assert!(ok(&ui), "{}", trouble(&ui));
        let m = ui.lobby.model.as_mut().unwrap();
        m.set_mode_key("join");
        m.set_taken_elsewhere(vec!["orange".into()]);
        m.set_join_name("Cleo");
        assert_eq!(m.plan.colour, "sky", "the first free one");
        assert_eq!(m.view().join_pcolours, "-a-----");
        choose_colour(m, None, None);
        assert_eq!(m.plan.colour, "sky", "no colour is picked when joining");
        let mut solo = model(&c, Plan::new("ultimate", "local", vec![Seat::with(0, "here", "keyboard", 0), Seat::new(1)]));
        assert!(!solo.ok_enabled(), "alone: no name, no colour, no Start");
        assert!(solo.trouble.join(" ").contains("Type a name"), "{:?}", solo.trouble);
        solo.set_name(0, "Ann");
        assert!(!solo.ok_enabled() && solo.trouble.join(" ").contains("Click a colour"), "{:?}", solo.trouble);
        choose_colour(&mut solo, Some(Swatch::Seat(0)), None);
        assert!(solo.ok_enabled(), "{:?}", solo.trouble);
        assert_eq!(next_free("c.t...."), Some(1));
        assert_eq!(next_free("tc....."), Some(2));
        assert_eq!(next_free("......."), Some(0));
    }

    fn home_with(remembered: bool) -> std::sync::MutexGuard<'static, ()> {
        let g = TEST_HOME_LOCK.lock().unwrap_or_else(|e| e.into_inner());
        let home = unsafe { iq_common::test_support::scratch_home("vu_lobby_setup") };
        let _ = std::fs::remove_dir_all(home.join(".config"));
        std::env::set_var("SGW_TAILSCALE_STATUS", "none");
        if remembered {
            iq_sgwplay::me::remember("Ann", "sky");
        }
        g
    }

    fn setup_home() -> std::sync::MutexGuard<'static, ()> {
        home_with(true)
    }

    fn key(code: i64) -> MenuEv {
        MenuEv::Key { code, ctrl: false, shift: false, alt: false }
    }

    fn click(ui: &mut Ui, c: &mut Ctx, x: f32, y: f32) {
        let k = ui.size / crate::canvas::ui_scale(ui.size).max(0.1);
        let kk = (k.x / 1600.0).min(k.y / 900.0);
        let ofs = (k - bevy::prelude::Vec2::new(1600.0, 900.0) * kk) * 0.5;
        input(ui, c, MenuEv::Click { x: ofs.x + x * kk, y: ofs.y + y * kk, right: false });
    }

    fn mid(b: Bx) -> (f32, f32) {
        (b.0 + b.2 * 0.5, b.1 + b.3 * 0.5)
    }

    fn lv(ui: &Ui) -> iq_sgwplay::lobby::LobbyView {
        ui.lobby.model.as_ref().unwrap().view()
    }

    #[test]
    fn the_setup_rows_come_first_and_host_seats_everyone_here() {
        let _g = setup_home();
        let (mut ui, mut h, mut sim, mut cam) = ui_ctx("setup_host");
        let mut c = Ctx { h: &mut h, sim: &mut sim, cam: &mut cam };
        open_net(&mut ui, &mut c, "host", "");
        let v = lv(&ui);
        assert!(ui.lobby.model.as_ref().unwrap().in_setup() && v.setup.on && v.setup.back && v.modes.is_empty());
        assert_eq!((v.setup.rows.len(), v.setup.rows[0].label.as_str(), v.setup.rows[0].name.as_str()), (2, "You", "Ann"));
        assert_eq!((v.setup.rows[1].label.as_str(), v.setup.rows[1].count.as_str()), ("Network", "up to 1 player"));
        assert_eq!(v.setup.rows[0].device, "Xbox 360 Controller", "a pad plugged in: row 1 plays with it");
        assert_eq!(v.ok_text, "Next");
        assert!(v.ok_enabled, "a remembered name: Next is on at once ({})", v.trouble);
        let t = texts(&ui);
        for w in ["You", "+ Add another player on this PC (not common)", "Network", "Next", "Cancel", "Back"] {
            assert!(t.iter().any(|s| s == w), "{w} in {t:?}");
        }
        assert!(t.iter().all(|s| !s.contains("LAN")), "{t:?}");
        let l = setup_layout(&v);
        let (x, y) = mid(l.add_here.unwrap());
        click(&mut ui, &mut c, x, y);
        let v = lv(&ui);
        assert_eq!(v.setup.rows.iter().map(|r| r.label.as_str()).collect::<Vec<_>>(), ["You", "Player 2", "Network"]);
        assert_eq!((v.setup.rows[1].label.as_str(), v.setup.rows[1].device.as_str()), ("Player 2", "Keyboard"), "the pad is yours: the keyboard");
        assert!(!v.ok_enabled && v.trouble.contains("Player 2"), "a name for Player 2: {}", v.trouble);
        let (x, y) = mid(setup_layout(&v).rows[1].name.unwrap());
        click(&mut ui, &mut c, x, y);
        input(&mut ui, &mut c, MenuEv::Text("Bo".into()));
        input(&mut ui, &mut c, key(KEY_ENTER));
        assert_eq!(lv(&ui).setup.rows[1].name, "Bo");
        assert!(setup_layout(&lv(&ui)).add_net.is_none(), "the network row is there already");
        let b = setup_layout(&lv(&ui)).rows[2].count.unwrap();
        click(&mut ui, &mut c, b.0 + b.2 - 10.0, b.1 + 10.0);
        let v = lv(&ui);
        assert_eq!((v.setup.rows[2].label.as_str(), v.setup.rows[2].count.as_str()), ("Network", "up to 2 players"));
        let t = texts(&ui);
        assert!(t.iter().any(|s| s == "on the local network or over Tailscale") && t.iter().any(|s| s == "Remove"), "{t:?}");
        input(&mut ui, &mut c, key(KEY_ENTER));
        let v = lv(&ui);
        assert!(v.setup.back && !v.setup.on && v.host && v.modes.is_empty(), "{:?}", v.modes);
        assert!(v.title.ends_with(": host a game") && v.tell == iq_sgwplay::lobby::OPEN_FIRST, "{} / {}", v.title, v.tell);
        assert_eq!(v.setup.summary, "On this PC: Ann (you), Bo. Over the network: up to 2 more players may join.");
        let t = texts(&ui);
        assert!(t.iter().any(|s| s == "Back") && t.iter().any(|s| *s == v.setup.summary) && t.iter().all(|s| s != "Your name"), "{t:?}");
        let (x, y) = mid(BACK_BTN);
        click(&mut ui, &mut c, x, y);
        assert!(lv(&ui).setup.on && lv(&ui).setup.rows.len() == 3);
        click(&mut ui, &mut c, x, y);
        assert!(ui.lobby.model.as_ref().unwrap().choosing());
        let (x, y) = mid(HOST_BTN);
        click(&mut ui, &mut c, x, y);
        assert!(lv(&ui).setup.on && lv(&ui).setup.rows.len() == 3, "{:?}", lv(&ui).setup.rows);
        input(&mut ui, &mut c, key(KEY_ENTER));
        assert_eq!(ui.lobby.model.as_ref().unwrap().mode_key(), "host");
        input(&mut ui, &mut c, key(KEY_ENTER));
        let plan = ui.plan.clone().expect("the host's plan");
        assert_eq!(plan.mode, "host");
        let here: Vec<(&str, &str)> = plan.seats.iter().filter(|s| s.kind == "here").map(|s| (s.name.as_str(), s.device.as_str())).collect();
        assert_eq!(here, [("Ann", "pad0"), ("Bo", "keyboard")]);
        assert_eq!(plan.seats.iter().filter(|s| s.kind == "net").count(), 2);
        assert!(plan.share_screen, "one monitor: they share this window");
        assert_eq!(ui.net_asks, vec![NetAsk::Host]);
        assert!(ui.lobby.waiting, "the waiting room");
        assert_eq!(ui.lobby.added.iter().map(|p| (p.name.as_str(), p.controls.as_str())).collect::<Vec<_>>(), [("Bo", "keyboard")], "Bo is a row of the one list");
        assert_eq!(ui.lobby.added_devs, ["keyboard"]);
        let cfg = crate::netplay::NetConfig::from_plan(&plan).unwrap();
        assert_eq!((cfg.name.as_str(), cfg.colour.as_str(), c.h.s.net_name.as_str()), ("Ann", "sky", "Ann"), "the host is Ann, not the keyboard's Bo");
        assert_eq!(crate::netplay::NetConfig::from_plan(&plan).unwrap().open_seats, vec![1, 2, 3], "a place for Bo and two for the network");
        assert!(c.h.plan_several_here() && c.h.kb_own_seat(), "the pad Ann's, the keyboard Bo's");
        let (mut ui, mut h, mut sim, mut cam) = ui_ctx("setup_nopad");
        h.devices.clear();
        let mut c = Ctx { h: &mut h, sim: &mut sim, cam: &mut cam };
        open_net(&mut ui, &mut c, "host", "");
        assert_eq!(lv(&ui).setup.rows[0].device, "Keyboard");
        assert_eq!(ui.lobby.model.as_ref().unwrap().plan.seats[0].device, iq_sgwplay::seats::KEYBOARD);
    }

    #[test]
    fn joining_takes_the_player_on_this_pc_along() {
        let _g = setup_home();
        let (mut ui, mut h, mut sim, mut cam) = ui_ctx("setup_join");
        h.devices.push(Dev { id: 1, name: "Pad B".into(), raw: Default::default(), entity: None });
        let mut c = Ctx { h: &mut h, sim: &mut sim, cam: &mut cam };
        open_net(&mut ui, &mut c, "join", "my-desk");
        input(&mut ui, &mut c, MenuEv::Btn { index: jb::DPAD_DOWN, dev: 1 });
        input(&mut ui, &mut c, MenuEv::Btn { index: jb::A, dev: 1 });
        assert_eq!(lv(&ui).setup.rows.len(), 2);
        input(&mut ui, &mut c, MenuEv::Btn { index: jb::Y, dev: 1 });
        let v = lv(&ui);
        assert!(v.board.open);
        assert!(texts(&ui).iter().any(|s| *s == v.board.title), "the board is drawn");
        let k = board_keys(v.board.labels.len())[1];
        click(&mut ui, &mut c, k.0 + 10.0, k.1 + 10.0);
        input(&mut ui, &mut c, MenuEv::Btn { index: jb::START, dev: 1 });
        assert!(!lv(&ui).board.open);
        assert_eq!(lv(&ui).setup.rows[1].name, "B");
        {
            let m = ui.lobby.model.as_mut().unwrap();
            m.set_row_name(1, "Bo");
            assert_eq!(m.plan.seats[m.me_seat()].device, "pad0");
        }
        input(&mut ui, &mut c, MenuEv::Btn { index: jb::START, dev: 1 });
        let v = lv(&ui);
        assert!(v.join && v.setup.back, "{:?}", v.mode);
        assert_eq!(v.setup.summary, "Joining together from this PC: Ann (you), Bo.");
        assert!(v.join_pcolours.is_empty());
        let t = texts(&ui);
        assert!(t.iter().all(|s| s != "Your name") && t.iter().any(|s| s == "Back"), "{t:?}");
        input(&mut ui, &mut c, key(KEY_ENTER));
        let plan = ui.plan.clone().expect("the join plan");
        assert_eq!((plan.mode.as_str(), plan.name.as_str(), plan.colour.as_str(), plan.address.as_str()), ("join", "Ann", "sky", "my-desk"));
        assert_eq!(plan.extra.iter().map(|s| (s.name.as_str(), s.device.as_str(), s.index)).collect::<Vec<_>>(), [("Bo", "pad1", -1)]);
        assert_eq!(ui.net_asks, vec![NetAsk::Join]);
        assert_eq!(c.h.s.net_name, "Ann");
        assert_eq!(ui.lobby.added.iter().map(|p| p.name.as_str()).collect::<Vec<_>>(), ["Bo"], "Bo is sent to the host as a row of its one list");
        let cfg = crate::netplay::NetConfig::from_plan(&plan).unwrap();
        assert_eq!((cfg.name.as_str(), cfg.device.as_str()), ("Ann", "pad0"));
        assert_eq!(c.h.plan_controls_key(&cfg.device).as_deref(), Some("Xbox 360 Controller"), "Ann's pad, with no controls step");
        assert_eq!((c.h.pad_device(), c.h.pad2_device()), (0, 1), "Ann's pad first, Bo's this computer's second");
        assert_eq!(c.h.plan_names, ["Ann", "Bo"]);
    }

    #[test]
    fn multiplayer_opens_on_host_or_join() {
        let _g = setup_home();
        let (mut ui, mut h, mut sim, mut cam) = ui_ctx("setup_choose");
        let mut c = Ctx { h: &mut h, sim: &mut sim, cam: &mut cam };
        menu::choose(&mut ui, &mut c, "multiplayer");
        let m = ui.lobby.model.as_ref().unwrap();
        assert!(ui.lobby.open && m.choosing() && m.step() == Some(iq_sgwplay::lobby::Step::Choose));
        let v = lv(&ui);
        assert!(v.setup.choose && !v.setup.on && !v.setup.back && v.modes.is_empty() && v.ok_text.is_empty() && !v.ok_enabled);
        let t = texts(&ui);
        for w in ["Host", "Join", "Cancel", v.setup.host_words.as_str(), v.setup.join_words.as_str()] {
            assert!(t.iter().any(|s| s == w), "{w} in {t:?}");
        }
        assert!(t.iter().all(|s| s != "Next" && s != "You" && s != "Back" && !s.contains("LAN")), "{t:?}");
        for (size, kind) in [(1280.0, 800.0), (1280.0, 820.0)].into_iter().flat_map(|(x, y)| [iq_pad::InputKind::KeyboardMouse, iq_pad::InputKind::Pad].map(|k| (bevy::prelude::Vec2::new(x, y), k))) {
            let mut cv = Canvas::scaled(size);
            draw(&ui, &mut cv, kind);
            let r = cv.real_size();
            for it in &cv.items {
                if let crate::ui::canvas::Item::Text { x, y, w, s, size, .. } = it {
                    let x1 = x + if *w > 0.0 { *w } else { super::canvas::measure(s, *size) };
                    assert!(*x >= -0.5 && y - size >= -0.5 && x1 <= r.x + 0.5 && *y <= r.y + 0.5, "the choice at {size}: {it:?}");
                }
            }
        }
        let (x, y) = mid(HOST_BTN);
        click(&mut ui, &mut c, x, y);
        let v = lv(&ui);
        assert!(v.setup.on && v.setup.back && ui.lobby.model.as_ref().unwrap().in_setup());
        assert_eq!(v.setup.rows.iter().map(|r| r.label.as_str()).collect::<Vec<_>>(), ["You", "Network"]);
        assert_eq!((v.setup.rows[0].name.as_str(), v.setup.rows[0].device.as_str()), ("Ann", "Xbox 360 Controller"));
        assert_eq!(v.ok_text, "Next");
        assert!(texts(&ui).iter().any(|s| s == "Back"));
        input(&mut ui, &mut c, key(KEY_ESCAPE));
        assert!(ui.lobby.open && ui.lobby.model.as_ref().unwrap().choosing(), "Esc on the rows: back to Host or Join");
        let (x, y) = mid(JOIN_BTN);
        click(&mut ui, &mut c, x, y);
        let v = lv(&ui);
        let m = ui.lobby.model.as_ref().unwrap();
        assert!(v.setup.on && m.in_setup() && !m.can_add_net() && v.setup.add_net.is_empty());
        assert_eq!(v.setup.rows.iter().map(|r| r.label.as_str()).collect::<Vec<_>>(), ["You"]);
        let (x, y) = mid(BACK_BTN);
        click(&mut ui, &mut c, x, y);
        assert!(ui.lobby.model.as_ref().unwrap().choosing());
        input(&mut ui, &mut c, key(KEY_LEFT));
        assert_eq!(lv(&ui).setup.choose_focus, 0, "Left: Host framed");
        input(&mut ui, &mut c, key(KEY_RIGHT));
        assert_eq!(lv(&ui).setup.choose_focus, 1, "Right: Join framed");
        input(&mut ui, &mut c, key(KEY_LEFT));
        input(&mut ui, &mut c, key(KEY_ENTER));
        assert_eq!(lv(&ui).setup.rows.iter().map(|r| r.label.as_str()).collect::<Vec<_>>(), ["You", "Network"]);
        input(&mut ui, &mut c, MenuEv::Btn { index: jb::B, dev: 0 });
        assert!(ui.lobby.model.as_ref().unwrap().choosing());
        input(&mut ui, &mut c, MenuEv::Btn { index: jb::DPAD_RIGHT, dev: 0 });
        input(&mut ui, &mut c, MenuEv::Btn { index: jb::A, dev: 0 });
        assert_eq!(lv(&ui).setup.rows.iter().map(|r| r.label.as_str()).collect::<Vec<_>>(), ["You"]);
        input(&mut ui, &mut c, key(KEY_ESCAPE));
        input(&mut ui, &mut c, key(KEY_ESCAPE));
        assert!(!ui.lobby.open && ui.net_asks.is_empty(), "{:?}", ui.net_asks);
    }

    #[test]
    fn the_setup_fits_a_small_window() {
        let _g = setup_home();
        let (mut ui, mut h, mut sim, mut cam) = ui_ctx("setup_fit");
        h.devices.push(Dev { id: 1, name: "Pad B".into(), raw: Default::default(), entity: None });
        let mut c = Ctx { h: &mut h, sim: &mut sim, cam: &mut cam };
        open_net(&mut ui, &mut c, "host", "");
        {
            let m = ui.lobby.model.as_mut().unwrap();
            m.add_here();
            m.add_net();
            m.step_net(1);
            m.n_screens = 2;
            m.set_row_name(1, "");
        }
        let check = |ui: &Ui, what: &str| {
            for (size, kind) in [(1280.0, 800.0), (1280.0, 820.0)].into_iter().flat_map(|(x, y)| [iq_pad::InputKind::KeyboardMouse, iq_pad::InputKind::Pad].map(|k| (bevy::prelude::Vec2::new(x, y), k))) {
                let mut cv = Canvas::scaled(size);
                draw(ui, &mut cv, kind);
                let r = cv.real_size();
                for it in &cv.items {
                    let (x0, y0, x1, y1) = match it {
                        crate::ui::canvas::Item::Rect { x, y, w, h, .. } | crate::ui::canvas::Item::Frame { x, y, w, h, .. } => (*x, *y, x + w, y + h),
                        crate::ui::canvas::Item::Text { x, y, w, s, size, .. } => (*x, y - size, x + if *w > 0.0 { *w } else { super::canvas::measure(s, *size) }, *y),
                        crate::ui::canvas::Item::Disc { p, r, .. } => (p.x - r, p.y - r, p.x + r, p.y + r),
                        _ => continue,
                    };
                    assert!(x0 >= -0.5 && y0 >= -0.5 && x1 <= r.x + 0.5 && y1 <= r.y + 0.5, "{what} at {size}: {it:?}");
                }
            }
            let v = lv(ui);
            let l = setup_layout(&v);
            let bottom = l.rows.iter().map(|b| b.y + SETUP_H).fold(l.note_y, f32::max).max(l.add_here.or(l.add_net).map_or(0.0, |b| b.1 + b.3));
            assert!(bottom < 40.0 + 820.0 - 140.0 - 16.0, "{what}: the setup ends at {bottom}");
            for b in l.rows.iter().flat_map(|r| [r.name, r.device, r.screen, r.count, r.remove]).flatten().chain([l.add_here, l.add_net].into_iter().flatten()).chain([OK_BTN, CANCEL_BTN, BACK_BTN]) {
                assert!(b.0 >= PANEL.0 && b.0 + b.2 <= PANEL.0 + 900.0 && b.1 >= PANEL.1 && b.1 + b.3 <= PANEL.1 + 820.0, "{what}: {b:?}");
            }
        };
        check(&ui, "the rows");
        assert_eq!(lv(&ui).setup.rows.len(), 3);
        assert!(lv(&ui).setup.rows.iter().all(|r| r.kind == 2 || !r.screen.is_empty()), "the monitor choosers drawn too");
        input(&mut ui, &mut c, MenuEv::Btn { index: jb::Y, dev: 0 });
        assert!(lv(&ui).board.open);
        check(&ui, "the letter board");
        input(&mut ui, &mut c, MenuEv::Btn { index: jb::START, dev: 0 });
        ui.lobby.model.as_mut().unwrap().set_row_name(1, "Bo");
        ui.lobby.model.as_mut().unwrap().set_row_colour(1, 2);
        assert!(ui.lobby.model.as_mut().unwrap().next(), "{:?}", ui.lobby.model.as_ref().unwrap().trouble);
        check(&ui, "Host");
        ui.lobby.model.as_mut().unwrap().set_mode_key("join");
        check(&ui, "Join");
    }

    #[test]
    fn the_room_shows_before_the_calibration_and_ready_or_start_calibrates() {
        use crate::netplay::{JoinScreen, NetPhase, NetRole, NetStatus, PlayerRow};
        let _g = home_with(false);
        let row = |n: u8, name: &str, seat: i8, you: bool, host: bool, controls: &str, ready: bool| PlayerRow { n, name: name.into(), seat, you, host, rtt_ms: 0.0, controls: controls.into(), colour: String::new(), ready };
        let host_st = |cy: &str, ready: bool| {
            let mut st = NetStatus { role: Some(NetRole::Host), phase: NetPhase::Playing, my_name: "Ann".into(), host_name: "Ann".into(), port: 47070, ..Default::default() };
            st.players = vec![row(0, "Ann", 0, true, true, "Xbox 360 Controller", false), row(1, "Cy", 1, false, false, cy, ready)];
            st
        };
        let join_st = || {
            let mut st = NetStatus { role: Some(NetRole::Join), phase: NetPhase::Joined, my_name: "Cy".into(), my_n: 1, my_seat: 1, host_name: "Ann".into(), port: 47070, join_screen: JoinScreen::Waiting, ..Default::default() };
            st.players = vec![row(0, "Ann", 0, false, true, "Pad Alpha", false), row(1, "Cy", 1, true, false, "Xbox 360 Controller", false)];
            st
        };
        let fresh = |tag: &str| {
            let (ui, mut h, sim, cam) = ui_ctx(tag);
            h.s.calibrated.clear();
            let k = h.pad_choices().into_iter().find(|p| p.2 == 0).map(|p| p.0).expect("the pad is a choice");
            assert!(h.set_controls(&k) || h.controls_now() == k);
            (ui, h, sim, cam)
        };
        let shown = |ui: &Ui, c: &Ctx| {
            let mut cv = Canvas::new(ui.size);
            crate::ui::calib::draw(ui, c, &mut cv);
            cv.items.iter().filter_map(|it| if let crate::ui::canvas::Item::Text { s, .. } = it { Some(s.clone()) } else { None }).collect::<Vec<_>>()
        };
        let skip_by_pad = |ui: &mut Ui, c: &mut Ctx, dev: i64| {
            crate::ui::calib::tick(ui, c, crate::ui::calib::QUIET + 0.1);
            crate::ui::calib::input(ui, c, MenuEv::Raw(PadEvent::Button { device: dev, index: 1, pressed: true }));
        };

        let (mut ui, mut h, mut sim, mut cam) = fresh("calib_offer");
        let mut c = Ctx { h: &mut h, sim: &mut sim, cam: &mut cam };
        ui.tick = 5;
        open_waiting(&mut ui, &mut c);
        assert!(!ui.startup_calib_due(&c), "no calibration over the waiting room as it opens");
        ui.lobby.open = false;
        ui.lobby.waiting = false;
        open(&mut ui, &mut c, "");
        assert!(!ui.startup_calib_due(&c), "nor over Multiplayer's setup");
        ui.lobby.open = false;
        open(&mut ui, &mut c, "pickup");
        assert!(ui.startup_calib_due(&c), "a game alone from the menu (its name and colour): offered as before");
        assert!(!ui.startup_calib_due(&c), "once");
        let (mut ui, mut h, mut sim, mut cam) = fresh("calib_offer2");
        let mut c = Ctx { h: &mut h, sim: &mut sim, cam: &mut cam };
        open_waiting(&mut ui, &mut c);
        assert!(!ui.startup_calib_due(&c));
        ui.lobby.open = false;
        ui.lobby.waiting = false;
        ui.tick = 5000;
        ui.menu.visible = true;
        assert!(ui.startup_calib_due(&c), "on the main menu after the lobby");

        let (mut ui, mut h, mut sim, mut cam) = fresh("calib_host");
        let mut c = Ctx { h: &mut h, sim: &mut sim, cam: &mut cam };
        ui.net = Some(host_st("Pad Alpha", true));
        open_waiting(&mut ui, &mut c);
        room_tick(&mut ui, &mut c);
        room_tick(&mut ui, &mut c);
        assert!(ui.lobby.open && ui.calib.is_none(), "the room first");
        let v = room_view(&ui);
        assert!(v.calibrate_text.starts_with(room::CALIBRATE_NEEDED), "{}", v.calibrate_text);
        input(&mut ui, &mut c, key(KEY_ENTER));
        {
            let k = ui.calib.as_ref().expect("Start Game calibrates the pad first");
            assert!(k.room && k.intro && k.current_player() == "Ann");
        }
        assert!(!ui.lobby.open && ui.lobby.calibrating && ui.lobby.after_calib == Some(true));
        assert!(!ui.lobby.room.as_ref().unwrap().started(), "the game waits for the calibration");
        assert!(wire_controls(&ui, c.h.pad_device(), "Xbox 360 Controller".into()).starts_with(CALIBRATING_MARK), "the joiners are told");
        let t = shown(&ui, &c);
        assert!(t.iter().any(|s| s == "Ann's gamepad") && t.iter().any(|s| s == crate::ui::calib::SKIP_LABEL), "{t:?}");
        assert!(t.iter().any(|s| s == crate::ui::calib::intro_room(c.h.hint_kind())), "{t:?}");
        skip_by_pad(&mut ui, &mut c, 0);
        assert!(ui.calib.is_none() && crate::ui::calib::is_calibrated(&c, "Xbox 360 Controller"));
        let mut std_binds = crate::bindings::Bindings::new();
        std_binds.defaults();
        assert_eq!(c.h.bind1.to_json(), std_binds.to_json(), "Skip: the standard controls");
        room_tick(&mut ui, &mut c);
        assert!(ui.lobby.room.as_ref().unwrap().started() && !ui.lobby.open, "then the game starts");

        let (mut ui2, mut h2, mut sim2, mut cam2) = fresh("calib_stored");
        let mut c2 = Ctx { h: &mut h2, sim: &mut sim2, cam: &mut cam2 };
        c2.h.s.calibrated = "Xbox 360 Controller;".into();
        ui2.net = Some(host_st("Pad Alpha", true));
        open_waiting(&mut ui2, &mut c2);
        room_tick(&mut ui2, &mut c2);
        room_tick(&mut ui2, &mut c2);
        assert_eq!(room_view(&ui2).calibrate_text, room::CALIBRATE_PAD, "PO 12-21 (queue item 27): calibrated: still offered while a pad is here");
        input(&mut ui2, &mut c2, key(KEY_ENTER));
        assert!(ui2.calib.is_none() && ui2.lobby.room.as_ref().unwrap().started(), "a stored calibration: not again");

        ui2.net = Some(host_st(&format!("{CALIBRATING_MARK}Pad Alpha"), false));
        ui2.lobby.room = None;
        open_waiting(&mut ui2, &mut c2);
        room_tick(&mut ui2, &mut c2);
        let v = room_view(&ui2);
        assert_eq!(v.rows[1].controller, "calibrating the pad");
        assert!(v.status.contains("Cy is calibrating the pad"), "{}", v.status);
        input(&mut ui2, &mut c2, key(KEY_ENTER));
        assert!(!ui2.lobby.room.as_ref().unwrap().started() && ui2.lobby.open, "Start Game waits for her Ready");

        let (mut ui, mut h, mut sim, mut cam) = fresh("calib_guest");
        let mut c = Ctx { h: &mut h, sim: &mut sim, cam: &mut cam };
        ui.net = Some(join_st());
        room_tick(&mut ui, &mut c);
        assert!(ui.lobby.open && ui.lobby.waiting && ui.calib.is_none(), "the joiner's room first");
        assert!(!ui.lobby.room.as_ref().unwrap().me_ready());
        input(&mut ui, &mut c, key(KEY_ENTER));
        assert!(ui.calib.as_ref().is_some_and(|k| k.current_player() == "Cy") && ui.lobby.after_calib == Some(false));
        room_tick(&mut ui, &mut c);
        assert!(!ui.lobby.open && !ui.lobby.room.as_ref().unwrap().me_ready(), "not ready while calibrating");
        crate::ui::calib::tick(&mut ui, &mut c, crate::ui::calib::QUIET + 0.1);
        crate::ui::calib::input(&mut ui, &mut c, key(KEY_SPACE));
        for _ in 0..40 {
            if ui.calib.is_none() {
                break;
            }
            crate::ui::calib::input(&mut ui, &mut c, key(KEY_ENTER));
        }
        assert!(ui.calib.is_none() && crate::ui::calib::is_calibrated(&c, "Xbox 360 Controller"), "calibrated, kept");
        room_tick(&mut ui, &mut c);
        assert!(ui.lobby.open && ui.lobby.room.as_ref().unwrap().me_ready(), "then Ready, in the room again");
        input(&mut ui, &mut c, key(KEY_ENTER));
        input(&mut ui, &mut c, key(KEY_ENTER));
        assert!(ui.calib.is_none() && ui.lobby.room.as_ref().unwrap().me_ready());

        let (mut ui, mut h, mut sim, mut cam) = fresh("calib_two");
        let mut c = Ctx { h: &mut h, sim: &mut sim, cam: &mut cam };
        c.h.devices.push(Dev { id: 1, name: "Wireless Controller".into(), raw: Default::default(), entity: None });
        ui.lobby.added = vec![vu_net::proto::HerePlayer { name: "Bo".into(), colour: "orange".into(), controls: "gamepad".into() }];
        ui.lobby.added_devs = vec!["pad1".into()];
        ui.net = Some(host_st("Pad Alpha", true));
        open_waiting(&mut ui, &mut c);
        room_tick(&mut ui, &mut c);
        room_tick(&mut ui, &mut c);
        assert_eq!(needs_calib(&ui, &c).iter().map(|p| p.1.as_str()).collect::<Vec<_>>(), ["Ann", "Bo"]);
        input(&mut ui, &mut c, key(KEY_ENTER));
        assert_eq!(ui.calib.as_ref().map(|k| k.current_player()), Some("Ann".into()));
        assert!(here_wire(&ui)[0].controls == "gamepad", "Bo's row is not marked while Ann's pad is calibrated");
        skip_by_pad(&mut ui, &mut c, 0);
        assert_eq!(ui.calib.as_ref().map(|k| (k.current_player(), k.current())), Some(("Bo".into(), Some(1))), "then Bo's pad");
        assert!(shown(&ui, &c).iter().any(|s| s == "Bo's gamepad"));
        assert!(here_wire(&ui)[0].controls.starts_with(CALIBRATING_MARK) && here_wire(&ui)[0].controls.chars().count() <= 8);
        assert!(!wire_controls(&ui, c.h.pad_device(), "Xbox 360 Controller".into()).starts_with(CALIBRATING_MARK));
        c.h.bind2.map.clear();
        skip_by_pad(&mut ui, &mut c, 1);
        assert!(ui.calib.is_none() && !c.h.bind2.map.is_empty(), "Bo's Skip set the second player's standard controls");
        assert!(crate::ui::calib::is_calibrated(&c, "Wireless Controller") && needs_calib(&ui, &c).is_empty());
        room_tick(&mut ui, &mut c);
        assert!(ui.lobby.room.as_ref().unwrap().started(), "then the game starts");
    }
}
