// SPDX-License-Identifier: MPL-2.0

use super::canvas::{measure, Align, Canvas};
use crate::netplay::{NetPhase, NetRole, NetStatus};
use bevy::prelude::{Color, Vec2};
use iq_lobby::{Controller, Member, Room, RoomView, RowState, StartRule, Task};

pub const GAME: &str = "Ultimate";

pub const DESIGN: Vec2 = Vec2::new(1280.0, 720.0);

fn words(r: &mut Room) {
    set_words(r, iq_pad::InputKind::KeyboardMouse);
    let w = &mut r.words;
    w.free_guest = "open: nobody yet".into();
    w.guest_head = "Press Ready when you are; the host starts the game.".into();
}

pub fn set_words(r: &mut Room, kind: iq_pad::InputKind) {
    use iq_pad::hints::{act, with_key};
    r.on_pad = kind.is_pad();
    let w = &mut r.words;
    w.start = with_key("Start Game", &act::CONFIRM, kind);
    w.ready = with_key("Ready", &act::CONFIRM, kind);
    w.not_ready = with_key("Not ready", &act::CONFIRM, kind);
    w.cancel = with_key("Cancel", &act::BACK, kind);
    w.leave = with_key("Leave Table", &act::BACK, kind);
    if !w.task_hint.is_empty() {
        w.task_hint = task_hint(kind);
    }
}

pub const TASKS: [(&str, &str); 4] = [("p_breakaway", "Breakaway practice"), ("match", "Full match"), ("pickup", "Pickup game"), ("p_offence", "Offence drill")];
pub const TASK_NEXT: iq_pad::hints::Ctl = iq_pad::hints::Ctl::new("Tab", "Y");

pub fn task_hint(kind: iq_pad::InputKind) -> String {
    format!("{}: another task", iq_pad::hints::hint(&TASK_NEXT, kind))
}

pub fn task_of_key(key: &str) -> Task {
    let key = crate::settings::net_game_or_default(key);
    let name = TASKS.iter().find(|t| t.0 == key).map_or(TASKS[0].1, |t| t.1);
    let words = crate::settings::net_game_words(&key);
    let mut c = words.chars();
    Task::new(name, &c.next().map(|f| f.to_uppercase().chain(c).collect::<String>()).unwrap_or_default())
}

pub fn controller_of(controls: &str) -> Controller {
    match controls.trim() {
        "" => Controller::Unknown,
        c if c.starts_with(super::lobby::CALIBRATING_MARK) => calibrating(),
        c if c.eq_ignore_ascii_case("Keyboard and mouse") || c.eq_ignore_ascii_case("keyboard") => Controller::Keyboard,
        _ => Controller::Kind("gamepad".into()),
    }
}

pub fn calibrating() -> Controller {
    Controller::Kind("calibrating the pad".into())
}

pub const CALIBRATE_NEEDED: &str = "Calibrate your pad (needed once)";
pub const CALIBRATE_PAD: &str = "Calibrate game pad";
pub const CALIBRATE_KEY: iq_pad::hints::Ctl = iq_pad::hints::Ctl::new("C", "X");

pub const HERE_MINE: &str = "(on this PC)";

pub const AFTER_START: &str = "After the start each player chooses the player they control on the Choose your player screen (each one's quickness and stamina shown), on either team (both on one team is fine).";

fn seat_names(n: &NetStatus) -> Vec<String> {
    let k = n.places.len().max(2);
    (0..k).map(|i| format!("Player {}", i + 1)).collect()
}

fn what(addr: &str) -> &'static str {
    let mut it = addr.split('.').map(|p| p.parse::<u32>().unwrap_or(999));
    match (it.next(), it.next()) {
        (Some(100), Some(b)) if (64..128).contains(&b) => "Tailscale",
        _ => "local network",
    }
}

fn rgb(key: &str) -> Option<(u8, u8, u8)> {
    if key.is_empty() { None } else { iq_sgwplay::seats::colour_rgb(key) }
}

pub fn host_addresses(n: &NetStatus, tailscale: Option<iq_sgwplay::tailscale::SelfInfo>) -> Vec<(String, String)> {
    let base: Vec<(String, String)> = n.addresses.iter().take(3).map(|a| (a.clone(), what(a).to_string())).collect();
    let mut v = iq_sgwplay::browser::with_tailscale_name(base, tailscale);
    v.truncate(4);
    v
}

pub fn new_room(n: &NetStatus) -> Room {
    let seats = seat_names(n);
    let s: Vec<&str> = seats.iter().map(|x| x.as_str()).collect();
    let mut r = if n.role == Some(NetRole::Host) {
        let addresses = host_addresses(n, None);
        Room::host(GAME, StartRule::HostDecides, &n.my_name, &s, 0, rgb(&n.my_colour), n.port, addresses)
    } else {
        let addr = if n.peer_addr.is_empty() { "the host".to_string() } else { n.peer_addr.clone() };
        let mut r = Room::guest(GAME, StartRule::HostDecides, &n.my_name, &s, &format!("Connecting to {addr} ..."));
        r.target = (!n.peer_addr.is_empty()).then(|| n.peer_addr.clone());
        r
    };
    r.guests_ready = true;
    words(&mut r);
    r.tasks = TASKS.iter().map(|t| t.1.to_string()).collect();
    r.words.task_hint = task_hint(if r.on_pad { iq_pad::InputKind::Pad } else { iq_pad::InputKind::KeyboardMouse });
    sync(&mut r, n);
    r
}

pub fn sync(r: &mut Room, n: &NetStatus) {
    let seats = seat_names(n);
    if r.seats != seats {
        r.seats = seats;
        r.who.resize(r.seats.len(), None);
    }
    let len = r.seats.len();
    let mut who: Vec<Option<Member>> = vec![None; len];
    let mine = r.me_ready();
    for p in &n.players {
        let seat = if p.host { 0 } else { p.seat };
        if seat < 0 || seat as usize >= len {
            continue;
        }
        let ready = if p.you && !r.is_host { mine } else { p.ready && !p.host };
        who[seat as usize] = Some(Member { name: p.name.clone(), colour: rgb(&p.colour), ready, controller: controller_of(&p.controls), ..Default::default() });
    }
    let me_n = if r.is_host { 0 } else { n.my_n };
    for h in &n.here {
        if h.seat < 0 || h.seat as usize >= len || who[h.seat as usize].is_some() {
            continue;
        }
        let name = if h.of == me_n { format!("{} {HERE_MINE}", h.name) } else { h.name.clone() };
        who[h.seat as usize] = Some(Member { name, colour: rgb(&h.colour), ready: true, controller: controller_of(&h.controls), ..Default::default() });
    }
    if r.is_host {
        if let Some(h) = who[0].as_mut() {
            h.colour = h.colour.or_else(|| rgb(&n.my_colour));
        }
        for i in 1..len {
            match (&r.who[i], &who[i]) {
                (Some(o), None) if !o.computer => r.left(Some(i), &format!("{} left", o.name)),
                (None, Some(m)) => r.joined(i, &m.name, m.colour),
                _ => {}
            }
        }
        if !r.started() {
            r.who = who;
        }
        r.connected = true;
    } else {
        let on = matches!(n.phase, NetPhase::Joined | NetPhase::Playing) && !n.players.is_empty();
        if on {
            if !r.connected {
                r.note.clear();
            }
            r.connected = true;
            r.host_seat = Some(0);
            let mine = r.my_controller();
            r.me = (n.my_seat >= 0 && (n.my_seat as usize) < len).then_some(n.my_seat as usize);
            r.who = who;
            if mine != Controller::Unknown {
                r.set_my_controller(mine);
            }
            if let Some(k) = n.host_settings.iter().find_map(|l| l.strip_prefix("task=")) {
                r.host_task(task_of_key(k));
            }
            if !n.host_name.is_empty() && n.peer_addr.is_empty() {
                r.target = None;
            }
        } else if r.connected {
            let why = if n.line.is_empty() { "Lost the host's table".to_string() } else { n.line.clone() };
            r.left(None, &why);
        }
    }
    let said: Vec<String> = n.host_settings.iter().filter_map(|l| l.split_once('=')).map(|(k, v)| format!("{} {v}", crate::ui::menu::host_setting_name(k))).filter(|l| !l.starts_with(' ')).collect();
    let mut set = vec![];
    if !said.is_empty() {
        let host = if n.host_name.is_empty() { n.my_name.clone() } else { n.host_name.clone() };
        set.push(format!("Set by the host ({host}): {}.", said.join(", ")));
    }
    set.extend(crate::aids::room_lines());
    set.push(AFTER_START.to_string());
    r.settings = set;
}

pub type Bx = (f32, f32, f32, f32);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Button {
    Start,
    Leave,
    Retry,
    TaskPrev,
    TaskNext,
    Calibrate,
    CtlStep(i32),
    Display,
    DispStep(usize, i32),
    DispDone,
    AddToggle,
    AddStep(i32, i32),
    AddName,
    AddConfirm,
}

pub fn password_words(line: &str) -> Option<String> {
    use iq_sgwplay::joinauth::{NEEDS, WRONG};
    if let Some(i) = line.find("Too many wrong passwords") {
        return Some(line[i..].trim().to_string());
    }
    [NEEDS, WRONG].into_iter().find(|w| line.trim_end().ends_with(w)).map(str::to_string)
}

#[derive(Clone, Debug, Default)]
pub struct Layout {
    pub dialog: Bx,
    pub title: (String, f32),
    pub head: Vec<(String, f32)>,
    pub addr_box: Option<Bx>,
    pub addr: Vec<(String, f32)>,
    pub rows: Vec<Bx>,
    pub settings_box: Option<Bx>,
    pub settings: Vec<(String, f32)>,
    pub status: Vec<(String, f32)>,
    pub error: Vec<(String, f32)>,
    pub buttons: Vec<(Button, Bx, String, bool)>,
    pub pw_box: Option<Bx>,
    pub pw_why: Vec<(String, f32)>,
    pub pw_field: Option<Bx>,
    pub task_box: Option<Bx>,
    pub task: Vec<(String, f32)>,
    pub task_detail: Vec<(String, f32)>,
    pub disp_rows: Vec<(Bx, String, String)>,
    pub disp_hint: Vec<(String, f32)>,
    pub add_link: Option<(Bx, f32)>,
    pub add_box: Option<Bx>,
    pub add_rows: Vec<(String, String, f32)>,
    pub add_field: Option<Bx>,
    pub add_note: Vec<(String, f32)>,
    pub ctl_line: Option<((String, f32, f32), (String, f32, f32))>,
}

const ADD_ROW: f32 = 32.0;
const ADD_LABEL: f32 = 110.0;
const ADD_ARROW: f32 = 40.0;
const ADD_VALUE: f32 = 220.0;

const W: f32 = 560.0;
const W_PLUS: f32 = 720.0;
const PAD: f32 = 14.0;
const SP: f32 = 8.0;
const ROW_H: f32 = 40.0;
const MIN_H: f32 = 470.0;

fn lh(size: f32) -> f32 {
    (size * 1.36).round()
}

fn base(top: f32, h: f32, size: f32) -> f32 {
    top + (h - 1.164 * size) * 0.5 + 0.928 * size
}

fn tw(s: &str, size: f32, bold: bool) -> f32 {
    measure(s, size) * if bold { 1.1 } else { 1.07 }
}

pub fn wrap(s: &str, w: f32, size: f32, bold: bool) -> Vec<String> {
    let mut out = vec![];
    for para in s.split('\n') {
        let mut line = String::new();
        for word in para.split(' ') {
            let t = if line.is_empty() { word.to_string() } else { format!("{line} {word}") };
            if !line.is_empty() && tw(&t, size, bold) > w {
                out.push(std::mem::take(&mut line));
                line = word.to_string();
            } else {
                line = t;
            }
        }
        out.push(line);
    }
    out
}

fn button_w(s: &str) -> f32 {
    76f32.max(tw(s, 14.0, true) + 28.0)
}

pub fn layout(v: &RoomView) -> Layout {
    let w_ = if v.calibrate_text.is_empty() && v.display_text.is_empty() { W } else { W_PLUS };
    let inner = w_ - 2.0 * PAD;
    let title = wrap(&v.title, inner, 17.0, true).into_iter().next().unwrap_or_default();
    let head = wrap(&v.head, inner, 13.0, false);
    let addr = if v.addresses.is_empty() { vec![] } else { wrap(&v.addresses, inner - 20.0, 20.0, true) };
    let set = if v.settings.is_empty() { vec![] } else { wrap(&v.settings, inner - 20.0, 13.0, false) };
    let mut status = wrap(&v.status, inner, 14.0, false);
    let error = wrap(&v.error, inner, 14.0, true);
    let why = if v.ask_password { wrap(&v.password_why, inner - 20.0, 14.0, true) } else { vec![] };
    let pw_h = if v.ask_password { 20.0 + why.len() as f32 * lh(14.0) + 8.0 + 32.0 } else { 0.0 };
    let arrows = if v.task_choose { 2.0 * 76.0 + 6.0 + 8.0 } else { 0.0 };
    let task_lines = if v.task.is_empty() { vec![] } else { wrap(&v.task, inner - 20.0 - arrows, 18.0, true) };
    let det_text = if v.task_choose && !v.task_hint.is_empty() { if v.task_detail.is_empty() { v.task_hint.clone() } else { format!("{}   ({})", v.task_detail, v.task_hint) } } else { v.task_detail.clone() };
    let det = if v.task.is_empty() || det_text.is_empty() { vec![] } else { wrap(&det_text, inner - 20.0 - arrows, 13.0, false) };
    let task_h = if task_lines.is_empty() { 0.0 } else { (16.0 + task_lines.len() as f32 * lh(18.0) + if det.is_empty() { 0.0 } else { 2.0 + det.len() as f32 * lh(13.0) }).max(if v.task_choose { 48.0 } else { 0.0 }) };
    let mut addr_h = if addr.is_empty() { 0.0 } else { (if v.task.is_empty() { 92f32 } else { 0.0 }).max(addr.len() as f32 * lh(20.0) + 12.0) };
    let mut set_h = if set.is_empty() { 0.0 } else { set.len() as f32 * lh(13.0) + 12.0 };
    let link_h = if v.add_text.is_empty() { 0.0 } else { lh(13.0) };
    let ctl_h = if v.controller_text.is_empty() { 0.0 } else { 30.0 };
    let add_note = if v.add_open && !v.add_note.is_empty() { wrap(&v.add_note, inner - 20.0, 13.0, false) } else { vec![] };
    let panel_h = if v.add_open && link_h > 0.0 { 20.0 + 3.0 * ADD_ROW + 2.0 * 6.0 + if add_note.is_empty() { 0.0 } else { 6.0 + add_note.len() as f32 * lh(13.0) } } else { 0.0 };
    let parts_of = |addr_h: f32, set_h: f32, status_n: usize, row_h: f32| -> Vec<f32> {
        let mut parts = vec![lh(17.0), head.len() as f32 * lh(13.0)];
        for h in [task_h, addr_h] {
            if h > 0.0 {
                parts.push(h);
            }
        }
        parts.extend(std::iter::repeat_n(row_h, v.rows.len()));
        for h in [ctl_h, link_h, panel_h, set_h, pw_h] {
            if h > 0.0 {
                parts.push(h);
            }
        }
        parts.extend([status_n as f32 * lh(14.0), error.len() as f32 * lh(14.0), 0.0, 32.0]);
        parts
    };
    let content_of = |parts: &[f32]| 2.0 * PAD + parts.iter().sum::<f32>() + SP * (parts.len() as f32 - 1.0);
    let mut row_h = ROW_H;
    for drop in 0..4 {
        let over = content_of(&parts_of(addr_h, set_h, status.len(), row_h)) - (DESIGN.y - 8.0);
        if panel_h <= 0.0 || over <= 0.0 {
            break;
        }
        match drop {
            0 => set_h = 0.0,
            1 => addr_h = 0.0,
            2 => row_h = (ROW_H - over / v.rows.len().max(1) as f32).max(34.0),
            _ => status.clear(),
        }
    }
    let parts = parts_of(addr_h, set_h, status.len(), row_h);
    let content = 2.0 * PAD + parts.iter().sum::<f32>() + SP * (parts.len() as f32 - 1.0);
    let h = MIN_H.max(content).min(DESIGN.y - 8.0);
    let (x0, y0) = ((DESIGN.x - w_) * 0.5, ((DESIGN.y - h) * 0.5).round());
    let mut l = Layout { dialog: (x0, y0, w_, h), ..Default::default() };
    let (x, mut y) = (x0 + PAD, y0 + PAD);
    let lines = |ls: &[String], top: f32, size: f32| -> Vec<(String, f32)> { ls.iter().enumerate().map(|(i, s)| (s.clone(), base(top + i as f32 * lh(size), lh(size), size))).collect() };
    l.title = (title, base(y, lh(17.0), 17.0));
    y += lh(17.0) + SP;
    l.head = lines(&head, y, 13.0);
    y += head.len() as f32 * lh(13.0) + SP;
    if task_h > 0.0 {
        l.task_box = Some((x, y, inner, task_h));
        let body = task_lines.len() as f32 * lh(18.0) + if det.is_empty() { 0.0 } else { 2.0 + det.len() as f32 * lh(13.0) };
        let ty = y + (task_h - body) * 0.5;
        l.task = lines(&task_lines, ty, 18.0);
        l.task_detail = lines(&det, ty + task_lines.len() as f32 * lh(18.0) + 2.0, 13.0);
        if v.task_choose {
            let by = y + (task_h - 32.0) * 0.5;
            let bx = x + inner - 8.0 - 76.0;
            l.buttons.push((Button::TaskNext, (bx, by, 76.0, 32.0), ">".into(), false));
            l.buttons.push((Button::TaskPrev, (bx - 6.0 - 76.0, by, 76.0, 32.0), "<".into(), false));
        }
        y += task_h + SP;
    }
    if addr_h > 0.0 {
        l.addr_box = Some((x, y, inner, addr_h));
        l.addr = lines(&addr, y + 6.0, 20.0);
        y += addr_h + SP;
    }
    for _ in &v.rows {
        l.rows.push((x, y, inner, row_h));
        y += row_h + SP;
    }
    if ctl_h > 0.0 {
        let b = base(y, ctl_h, 14.0);
        let cw = tw(&v.controller_text, 14.0, false);
        let label = if v.controller_change.is_empty() { String::new() } else { format!("{}:", v.controller_change) };
        let lx = x + cw + SP;
        l.ctl_line = Some(((v.controller_text.clone(), x, b), (label.clone(), lx, base(y, ctl_h, 13.0))));
        if !label.is_empty() {
            let ax = lx + tw(&label, 13.0, false) + SP;
            l.buttons.push((Button::CtlStep(-1), (ax, y, ADD_ARROW, ctl_h), "<".into(), false));
            l.buttons.push((Button::CtlStep(1), (ax + ADD_ARROW + SP, y, ADD_ARROW, ctl_h), ">".into(), false));
        }
        y += ctl_h + SP;
    }
    if link_h > 0.0 {
        let b = (x, y, tw(&v.add_text, 13.0, false), link_h);
        l.add_link = Some((b, base(y, link_h, 13.0)));
        l.buttons.push((Button::AddToggle, b, v.add_text.clone(), false));
        y += link_h + SP;
    }
    if panel_h > 0.0 {
        l.add_box = Some((x, y, inner, panel_h));
        let mut ry = y + 10.0;
        for (k, (label, value)) in [("Played with", &v.add_device), ("Monitor", &v.add_screen)].into_iter().enumerate() {
            l.add_rows.push((label.to_string(), value.clone(), base(ry, ADD_ROW, 14.0)));
            let ax = x + 10.0 + ADD_LABEL;
            l.buttons.push((Button::AddStep(k as i32, -1), (ax, ry, ADD_ARROW, ADD_ROW), "<".into(), false));
            l.buttons.push((Button::AddStep(k as i32, 1), (ax + ADD_ARROW + ADD_VALUE, ry, ADD_ARROW, ADD_ROW), ">".into(), false));
            ry += ADD_ROW + 6.0;
        }
        l.add_rows.push(("Name".into(), String::new(), base(ry, ADD_ROW, 14.0)));
        let close_w = button_w("Close");
        let add_w = button_w("Add");
        let cx = x + inner - 10.0 - close_w;
        let axx = cx - SP - add_w;
        let fx = x + 10.0 + ADD_LABEL;
        let field = (fx, ry, (axx - SP - fx).min(ADD_VALUE + 2.0 * ADD_ARROW), ADD_ROW);
        l.add_field = Some(field);
        l.buttons.push((Button::AddName, field, String::new(), false));
        l.buttons.push((Button::AddConfirm, (axx, ry, add_w, ADD_ROW), "Add".into(), true));
        l.buttons.push((Button::AddToggle, (cx, ry, close_w, ADD_ROW), "Close".into(), false));
        ry += ADD_ROW + 6.0;
        l.add_note = lines(&add_note, ry, 13.0);
        y += panel_h + SP;
    }
    if set_h > 0.0 {
        l.settings_box = Some((x, y, inner, set_h));
        l.settings = lines(&set, y + 6.0, 13.0);
        y += set_h + SP;
    }
    if pw_h > 0.0 {
        l.pw_box = Some((x, y, inner, pw_h));
        l.pw_why = lines(&why, y + 10.0, 14.0);
        let row = y + pw_h - 10.0 - 32.0;
        let label = tw("Password:", 15.0, false);
        let tw_ = button_w("Try again");
        let fx = x + 10.0 + label + SP;
        l.pw_field = Some((fx, row, x + inner - 10.0 - tw_ - SP - fx, 32.0));
        l.buttons.push((Button::Retry, (x + inner - 10.0 - tw_, row, tw_, 32.0), "Try again".into(), true));
        y += pw_h + SP;
    }
    l.status = lines(&status, y, 14.0);
    y += status.len() as f32 * lh(14.0) + SP;
    l.error = lines(&error, y, 14.0);
    let by = y0 + h - PAD - 32.0;
    let mut lx = x;
    for (which, text) in [(Button::Calibrate, &v.calibrate_text), (Button::Display, &v.display_text)] {
        if !text.is_empty() {
            let bw = button_w(text);
            l.buttons.push((which, (lx, by, bw, 32.0), text.clone(), false));
            lx += bw + SP;
        }
    }
    let mut bx = x0 + w_ - PAD;
    let leave_w = button_w(&v.leave_text);
    bx -= leave_w;
    let leave = (Button::Leave, (bx, by, leave_w, 32.0), v.leave_text.clone(), false);
    if !v.start_text.is_empty() {
        let sw = button_w(&v.start_text);
        l.buttons.push((Button::Start, (bx - SP - sw, by, sw, 32.0), v.start_text.clone(), true));
    }
    l.buttons.push(leave);
    if v.display_open {
        l.buttons.clear();
        let mut y = y0 + PAD + lh(17.0) + SP;
        l.disp_hint = lines(&wrap(&v.display_keys, inner, 13.0, false), y, 13.0);
        y += l.disp_hint.len() as f32 * lh(13.0) + SP;
        for (i, (label, value)) in v.display_lines.iter().enumerate() {
            let rb = (x, y, inner, ROW_H);
            l.disp_rows.push((rb, label.clone(), value.clone()));
            let ay = y + 4.0;
            l.buttons.push((Button::DispStep(i, -1), (x + 12.0 + 170.0 + 6.0, ay, 76.0, 32.0), "<".into(), false));
            l.buttons.push((Button::DispStep(i, 1), (x + inner - 4.0 - 76.0, ay, 76.0, 32.0), ">".into(), false));
            y += ROW_H + SP;
        }
        let dw = button_w("Done");
        l.buttons.push((Button::DispDone, (x0 + w_ - PAD - dw, by, dw, 32.0), "Done".into(), true));
    }
    l
}

pub fn button_at(v: &RoomView, x: f32, y: f32) -> Option<Button> {
    layout(v).buttons.iter().find(|b| x >= b.1 .0 && x <= b.1 .0 + b.1 .2 && y >= b.1 .1 && y <= b.1 .1 + b.1 .3).map(|b| b.0)
}

pub fn to_window(size: Vec2, b: Bx) -> Bx {
    let k = (size.x / DESIGN.x).min(size.y / DESIGN.y);
    let ofs = (size - DESIGN * k) * 0.5;
    (ofs.x + b.0 * k, ofs.y + b.1 * k, b.2 * k, b.3 * k)
}

fn hex(v: u32) -> Color {
    Color::srgb_u8((v >> 16) as u8, (v >> 8) as u8, v as u8)
}

pub fn draw(cv: &mut Canvas, v: &RoomView) {
    draw_typed(cv, v, 0);
}

pub fn draw_typed(cv: &mut Canvas, v: &RoomView, typed: usize) {
    draw_room(cv, v, typed, false);
}

pub fn draw_room(cv: &mut Canvas, v: &RoomView, typed: usize, add_typing: bool) {
    cv.rect(0.0, 0.0, cv.size.x, cv.size.y, Color::srgb_u8(56, 64, 80));
    cv.fit_design(DESIGN);
    let l = layout(v);
    let (x0, y0, w, h) = l.dialog;
    let inner = w - 2.0 * PAD;
    let x = x0 + PAD;
    cv.round(x0, y0, w, h, hex(0xf2f2f2), 8.0, hex(0x808080), 1.0);
    cv.text_b(x, l.title.1, -1.0, &l.title.0, 17.0, hex(0x202020), Align::Left, true);
    for (s, b) in &l.head {
        cv.text(x, *b, -1.0, s, 13.0, hex(0x404040), Align::Left);
    }
    if let Some((bx, by, bw, bh)) = l.addr_box {
        cv.round(bx, by, bw, bh, hex(0xe6eef6), 6.0, hex(0xe6eef6), 0.0);
        for (s, b) in &l.addr {
            cv.text_b(bx + 10.0, *b, -1.0, s, 20.0, hex(0x0d47a1), Align::Left, true);
        }
    }
    if v.display_open {
        cv.text_b(x, l.title.1, -1.0, "Display", 17.0, hex(0x202020), Align::Left, true);
        for (s, b) in &l.disp_hint {
            cv.text(x, *b, -1.0, s, 13.0, hex(0x404040), Align::Left);
        }
        for (i, ((rx, ry, rw, rh), label, value)) in l.disp_rows.iter().enumerate() {
            let on = i == v.display_at;
            cv.round(*rx, *ry, *rw, *rh, hex(if on { 0xd6e6f7 } else { 0xffffff }), 4.0, hex(if on { 0x2f6fb0 } else { 0xb0b0b0 }), 1.0);
            cv.text_b(rx + 12.0, base(*ry, *rh, 15.0), -1.0, label, 15.0, hex(0x202020), Align::Left, true);
            let vx = rx + 12.0 + 170.0 + 6.0 + 76.0;
            cv.text(vx, base(*ry, *rh, 15.0), rw - (vx - rx) - 4.0 - 76.0, value, 15.0, hex(0x101010), Align::Center);
        }
        draw_buttons(cv, v, &l);
        return;
    }
    if let Some((bx, by, bw, bh)) = l.task_box {
        cv.round(bx, by, bw, bh, hex(0x1f3f66), 6.0, Color::NONE, 0.0);
        for (s, b) in &l.task {
            cv.text_b(bx + 12.0, *b, -1.0, s, 18.0, Color::WHITE, Align::Left, true);
        }
        for (s, b) in &l.task_detail {
            cv.text(bx + 12.0, *b, -1.0, s, 13.0, hex(0xdbe6f3), Align::Left);
        }
    }
    for (r, &(rx, ry, rw, rh)) in v.rows.iter().zip(&l.rows) {
        let you = r.state == RowState::You;
        let bg = if you { 0xd6e6f7 } else if r.state == RowState::Free { 0xfffbe6 } else { 0xffffff };
        cv.round(rx, ry, rw, rh, hex(bg), 4.0, hex(if you { 0x2f6fb0 } else { 0xb0b0b0 }), 1.0);
        if v.show_colour {
            if let Some((cr, cg, cb)) = r.colour {
                cv.round(rx + 6.0, ry + 7.0, 6.0, rh - 14.0, Color::srgb_u8(cr, cg, cb), 3.0, Color::NONE, 0.0);
            }
        }
        let sx = if v.show_colour { 18.0 } else { 12.0 };
        cv.text_b(rx + sx, base(ry, rh, 15.0), -1.0, &r.seat, 15.0, hex(0x202020), Align::Left, true);
        let ink = match r.state {
            RowState::Free => 0xa06000,
            RowState::Computer => 0x707070,
            _ => 0x101010,
        };
        let who_w = rw - 142.0 - if r.badge.is_empty() { 0.0 } else { 120.0 };
        if r.controller.is_empty() {
            cv.fit(rx + 130.0, base(ry, rh, 15.0), &r.who, Align::Left, who_w / 1.07, 15.0, hex(ink));
        } else {
            cv.fit(rx + 130.0, base(ry + 1.0, 23.0, 15.0), &r.who, Align::Left, who_w / 1.07, 15.0, hex(ink));
            let ctl = format!("Controller: {}", r.controller);
            if r.controller_ok {
                cv.fit(rx + 130.0, base(ry + 22.0, 16.0, 12.0), &ctl, Align::Left, who_w / 1.07, 12.0, hex(0x2e6b30));
            } else {
                cv.text_b(rx + 130.0, base(ry + 22.0, 16.0, 12.0), who_w, &ctl, 12.0, hex(0xa85a00), Align::Left, true);
            }
        }
        if !r.badge.is_empty() {
            let (bx, by) = (rx + rw - 112.0 - 8.0, ry + (rh - 28.0) * 0.5);
            cv.round(bx, by, 112.0, 28.0, hex(if r.ready { 0x388e3c } else { 0x9e9e9e }), 14.0, Color::NONE, 0.0);
            cv.text_b(bx, base(by, 28.0, 14.0), 112.0, &r.badge, 14.0, Color::WHITE, Align::Center, true);
        }
    }
    if let Some(((t, tx, tb), (label, lx, lb))) = &l.ctl_line {
        cv.text(*tx, *tb, -1.0, t, 14.0, hex(0x202020), Align::Left);
        if !label.is_empty() {
            cv.text(*lx, *lb, -1.0, label, 13.0, hex(0x404040), Align::Left);
        }
    }
    if let Some(((lx, ly, lw, lh_), b)) = l.add_link {
        let c = if v.add_open { 0x404040 } else { 0x808080 };
        cv.text(lx, b, -1.0, &v.add_text, 13.0, hex(c), Align::Left);
        cv.rect(lx, ly + lh_ - 2.0, lw / 1.07, 1.0, hex(c));
    }
    if let Some((bx, by, bw, bh)) = l.add_box {
        cv.round(bx, by, bw, bh, hex(0xf8f8f8), 6.0, hex(0xc4c4c4), 1.0);
        for (label, value, b) in &l.add_rows {
            cv.text(bx + 10.0, *b, -1.0, label, 14.0, hex(0x303030), Align::Left);
            if label != "Name" {
                cv.fit(bx + 10.0 + ADD_LABEL + ADD_ARROW, *b, value, Align::Center, ADD_VALUE, 14.0, hex(0x101010));
            }
        }
        if let Some((fx, fy, fw, fh)) = l.add_field {
            cv.round(fx, fy, fw, fh, Color::WHITE, 3.0, hex(if add_typing { 0x2f6fb0 } else { 0x9a9a9a }), if add_typing { 2.0 } else { 1.0 });
            if v.add_name.is_empty() && !add_typing {
                cv.text(fx + 8.0, base(fy, fh, 14.0), -1.0, "type a name", 14.0, hex(0x9a9a9a), Align::Left);
            } else {
                cv.text(fx + 8.0, base(fy, fh, 14.0), -1.0, &format!("{}{}", v.add_name, if add_typing { "|" } else { "" }), 14.0, hex(0x101010), Align::Left);
            }
        }
        let warn = v.add_note == iq_lobby::addhere::NO_DEVICE;
        for (s, b) in &l.add_note {
            cv.text(bx + 10.0, *b, -1.0, s, 13.0, hex(if warn { 0xa85a00 } else { 0x505050 }), Align::Left);
        }
    }
    if let Some((bx, by, bw, bh)) = l.settings_box {
        cv.round(bx, by, bw, bh, hex(0xe6e6e6), 6.0, Color::NONE, 0.0);
        for (s, b) in &l.settings {
            cv.text(bx + 10.0, *b, -1.0, s, 13.0, hex(0x202020), Align::Left);
        }
    }
    if let Some((bx, by, bw, bh)) = l.pw_box {
        cv.round(bx, by, bw, bh, hex(0xfdf0ef), 6.0, hex(0xb3261e), 1.0);
        for (s, b) in &l.pw_why {
            cv.text_b(bx + 10.0, *b, -1.0, s, 14.0, hex(0xb3261e), Align::Left, true);
        }
        if let Some((fx, fy, fw, fh)) = l.pw_field {
            cv.text(bx + 10.0, base(fy, fh, 15.0), -1.0, "Password:", 15.0, hex(0x202020), Align::Left);
            cv.round(fx, fy, fw, fh, Color::WHITE, 3.0, hex(0x2f6fb0), 1.0);
            let dots = format!("{}|", "\u{2022}".repeat(typed.min(64)));
            cv.text(fx + 8.0, base(fy, fh, 15.0), -1.0, &dots, 15.0, hex(0x101010), Align::Left);
        }
    }
    for (s, b) in &l.status {
        cv.text(x, *b, inner, s, 14.0, hex(0x202020), Align::Center);
    }
    for (s, b) in &l.error {
        cv.text_b(x, *b, inner, s, 14.0, hex(0xb3261e), Align::Center, true);
    }
    draw_buttons(cv, v, &l);
}

fn draw_buttons(cv: &mut Canvas, v: &RoomView, l: &Layout) {
    for (which, (bx, by, bw, bh), text, primary) in &l.buttons {
        if *which == Button::AddName || (*which == Button::AddToggle && *text == v.add_text) {
            continue;
        }
        let enabled = *which != Button::Start || v.can_start;
        let (bg, border, ink) = match (enabled, *primary) {
            (false, p) => (0xe4e4e4, if p { 0x2f6fb0 } else { 0x9a9a9a }, 0x909090),
            (true, true) => (0x3a78bd, 0x2f6fb0, 0xffffff),
            (true, false) => (0xf4f4f4, 0x9a9a9a, 0x202020),
        };
        cv.round(*bx, *by, *bw, *bh, hex(bg), 4.0, hex(border), 1.0);
        cv.text_b(*bx, base(*by, *bh, 14.0), *bw, text, 14.0, hex(ink), Align::Center, true);
    }
}

pub fn row_texts(cv: &Canvas) -> Vec<String> {
    cv.items.iter().filter_map(|it| if let super::canvas::Item::Text { s, .. } = it { Some(s.clone()) } else { None }).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::netplay::{Place, PlayerRow};

    fn row(n: u8, name: &str, seat: i8, you: bool, host: bool, ready: bool, colour: &str) -> PlayerRow {
        PlayerRow { n, name: name.into(), seat, you, host, rtt_ms: 0.0, controls: String::new(), colour: colour.into(), ready }
    }

    fn places(k: usize, who: &[Option<&str>]) -> Vec<Place> {
        (0..k).map(|i| Place { seat: i as i8, label: format!("Place {}", i + 1), who: who.get(i).copied().flatten().map(|s| s.to_string()), open: i > 0 }).collect()
    }

    fn host_status() -> NetStatus {
        NetStatus {
            role: Some(NetRole::Host),
            phase: NetPhase::Playing,
            my_name: "Hosta".into(),
            host_name: "Hosta".into(),
            my_colour: "orange".into(),
            port: 47070,
            addresses: vec!["192.168.1.5".into(), "100.101.102.103".into()],
            players: vec![row(0, "Hosta", 0, true, true, false, "orange"), row(1, "Joanna", 1, false, false, false, "sky")],
            places: places(3, &[Some("Hosta"), Some("Joanna"), None]),
            ..Default::default()
        }
    }

    fn guest_status() -> NetStatus {
        NetStatus {
            role: Some(NetRole::Join),
            phase: NetPhase::Joined,
            my_name: "Joanna".into(),
            host_name: "Hosta".into(),
            my_n: 1,
            my_seat: 1,
            my_colour: "sky".into(),
            peer_addr: "192.168.1.5:47070".into(),
            players: vec![row(0, "Hosta", 0, false, true, false, ""), row(1, "Joanna", 1, true, false, false, "sky")],
            places: places(2, &[Some("Hosta"), Some("Joanna")]),
            ..Default::default()
        }
    }

    fn drawn(v: &RoomView, size: Vec2) -> Canvas {
        let mut cv = Canvas::new(size);
        draw(&mut cv, v);
        cv
    }

    #[test]
    fn the_drawn_room_says_what_the_room_view_says() {
        let r = new_room(&host_status());
        let v = r.view();
        assert_eq!(v.title, "Ultimate: waiting room (host)");
        assert_eq!(v.addresses, "On this local network: 192.168.1.5:47070\nOver Tailscale: 100.101.102.103:47070");
        let rows: Vec<(&str, &str, &str)> = v.rows.iter().map(|r| (r.seat.as_str(), r.who.as_str(), r.badge.as_str())).collect();
        assert_eq!(rows, vec![("Player 1", "Hosta (you, the host)", ""), ("Player 2", "Joanna", "Not ready"), ("Player 3", "open: nobody yet (the computer plays it if left empty)", "")]);
        assert_eq!(v.rows[0].state, RowState::You);
        assert_eq!(v.rows[2].state, RowState::Free);
        assert!(v.show_colour && v.rows[1].colour == Some((86, 180, 233)));
        assert_eq!(v.status, "Waiting for Joanna to press Ready.");
        assert_eq!((v.start_text.as_str(), v.leave_text.as_str(), v.can_start), ("Start Game (Enter)", "Cancel (Esc)", false));
        let cv = drawn(&v, Vec2::new(1280.0, 720.0));
        let texts = row_texts(&cv);
        let l = layout(&v);
        let mut want: Vec<String> = vec![v.title.clone()];
        want.extend(l.head.iter().map(|x| x.0.clone()));
        want.extend(v.addresses.lines().map(|s| s.to_string()));
        for r in &v.rows {
            want.push(r.seat.clone());
            want.push(r.who.clone());
            if !r.badge.is_empty() {
                want.push(r.badge.clone());
            }
        }
        want.extend(l.settings.iter().map(|x| x.0.clone()));
        want.push(v.status.clone());
        want.push(v.start_text.clone());
        want.push(v.leave_text.clone());
        assert_eq!(texts, want);
        let mut g = new_room(&guest_status());
        let v = g.view();
        assert_eq!(v.title, "Ultimate: joining 192.168.1.5:47070");
        assert!(v.addresses.is_empty() && !v.host);
        let rows: Vec<(&str, &str, &str)> = v.rows.iter().map(|r| (r.seat.as_str(), r.who.as_str(), r.badge.as_str())).collect();
        assert_eq!(rows, vec![("Player 1", "Hosta (host)", ""), ("Player 2", "Joanna (you)", "Not ready")]);
        assert_eq!(v.rows[1].state, RowState::You);
        assert_eq!((v.start_text.as_str(), v.leave_text.as_str(), v.can_start), ("Ready (Enter)", "Leave Table (Esc)", true));
        assert_eq!(v.status, "Seated at Player 2. Waiting for the host to start the game...");
        let texts = row_texts(&drawn(&v, Vec2::new(1920.0, 1080.0)));
        for r in &v.rows {
            assert!(texts.contains(&r.seat) && texts.contains(&r.who) && (r.badge.is_empty() || texts.contains(&r.badge)), "{texts:?}");
        }
        assert!(texts.contains(&v.title) && texts.contains(&v.status) && texts.contains(&v.start_text) && texts.contains(&v.leave_text));
        assert_eq!(g.toggle_ready(), Some(true));
        sync(&mut g, &guest_status());
        let v = g.view();
        assert_eq!((v.rows[1].badge.as_str(), v.rows[1].ready, v.start_text.as_str()), ("Ready", true, "Not ready (Enter)"));
    }

    #[test]
    fn host_start_waits_for_ready_and_the_red_line_says_who_left() {
        let mut st = host_status();
        let mut r = new_room(&st);
        assert!(r.announcing());
        assert_eq!(r.start(), Err("Waiting for Joanna to press Ready.".into()));
        assert_eq!(r.view().error, "Waiting for Joanna to press Ready.");
        st.players[1].ready = true;
        sync(&mut r, &st);
        let v = r.view();
        assert_eq!((v.rows[1].badge.as_str(), v.can_start), ("Ready", true));
        assert_eq!(v.status, "2/3 seats have people. Start Game fills the empty seats with the computer.");
        st.players.pop();
        sync(&mut r, &st);
        let v = r.view();
        assert_eq!(v.error, "Joanna left.");
        assert!(!v.can_start && v.rows[1].state == RowState::Free);
        st.players.push(row(2, "Joanna", 1, false, false, true, "sky"));
        sync(&mut r, &st);
        assert_eq!(r.view().error, "");
        assert!(r.start().is_ok());
        assert!(!r.announcing());
    }

    #[test]
    fn a_refused_password_is_asked_for_in_the_room() {
        let line = format!("The game at 192.168.1.5:47070 could not be joined. {}", iq_sgwplay::joinauth::WRONG);
        assert_eq!(password_words(&line).as_deref(), Some(iq_sgwplay::joinauth::WRONG));
        assert_eq!(password_words("The game at x could not be joined. Too many wrong passwords from this computer: try again in 4 seconds.").as_deref(), Some("Too many wrong passwords from this computer: try again in 4 seconds."));
        assert_eq!(password_words("The game is full."), None);
        let mut r = new_room(&guest_status());
        r.connected = false;
        r.ask_password(iq_sgwplay::joinauth::NEEDS);
        let v = r.view();
        assert!(v.ask_password && v.error.is_empty());
        let l = layout(&v);
        let (pb, f) = (l.pw_box.unwrap(), l.pw_field.unwrap());
        let d = l.dialog;
        assert!(pb.0 >= d.0 && pb.1 >= d.1 && pb.0 + pb.2 <= d.0 + d.2 && pb.1 + pb.3 < l.buttons.last().unwrap().1 .1, "the box above the buttons: {pb:?} {d:?}");
        assert!(f.0 > pb.0 && f.0 + f.2 < pb.0 + pb.2 && f.1 > pb.1 && f.1 + f.3 < pb.1 + pb.3);
        let retry = l.buttons.iter().find(|b| b.0 == Button::Retry).expect("Try again");
        assert_eq!(button_at(&v, retry.1 .0 + 4.0, retry.1 .1 + 4.0), Some(Button::Retry));
        let mut cv = Canvas::new(Vec2::new(1280.0, 720.0));
        draw_typed(&mut cv, &v, 4);
        let texts = row_texts(&cv);
        assert!(texts.iter().any(|t| t.starts_with("This game has a password")), "{texts:?}");
        assert!(texts.iter().any(|t| t == "\u{2022}\u{2022}\u{2022}\u{2022}|") && texts.iter().any(|t| t == "Try again"), "{texts:?}");
    }

    #[test]
    fn the_dialog_is_centred_and_its_buttons_inside_at_both_sizes() {
        let mut st = host_status();
        st.places = places(8, &[Some("Hosta"), Some("Joanna")]);
        for (name, st) in [("host", st), ("guest", guest_status())] {
            let v = new_room(&st).view();
            let l = layout(&v);
            assert_eq!(l.dialog.2, 560.0);
            for size in [Vec2::new(1280.0, 720.0), Vec2::new(1920.0, 1080.0)] {
                let d = to_window(size, l.dialog);
                assert!((d.0 + d.2 * 0.5 - size.x * 0.5).abs() < 1.0 && (d.1 + d.3 * 0.5 - size.y * 0.5).abs() < 1.0, "{name} {size}: centred {d:?}");
                assert!(d.0 >= 0.0 && d.1 >= 0.0 && d.0 + d.2 <= size.x && d.1 + d.3 <= size.y, "{name} {size}: inside {d:?}");
                assert!((d.2 / size.x - 560.0 / 1280.0).abs() < 1e-3, "{name}: Bridge's proportion");
                for (_, b, text, _) in &l.buttons {
                    let w = to_window(size, *b);
                    assert!(w.0 >= d.0 && w.1 >= d.1 && w.0 + w.2 <= d.0 + d.2 && w.1 + w.3 <= d.1 + d.3, "{name} {size}: {text} {w:?} in {d:?}");
                }
                let last = *l.rows.last().unwrap();
                assert!(last.1 + last.3 <= l.buttons[0].1 .1, "{name}: rows above the buttons");
            }
            for (which, b, ..) in &l.buttons {
                assert_eq!(button_at(&v, b.0 + 4.0, b.1 + 4.0), Some(*which));
            }
            assert_eq!(button_at(&v, 5.0, 5.0), None);
        }
        let mut st = host_status();
        st.places = places(4, &[Some("Hosta"), Some("Joanna")]);
        st.addresses.truncate(1);
        let mut r = new_room(&st);
        r.settings.clear();
        let l = layout(&r.view());
        assert_eq!((l.dialog.0, l.dialog.2), (360.0, 560.0));
        assert!((l.dialog.3 - 490.0).abs() <= 4.0, "{:?}", l.dialog);
    }

    #[test]
    fn the_task_band_controllers_and_display_are_drawn() {
        let mut st = host_status();
        st.players[1].controls = "Pad Alpha".into();
        let mut r = new_room(&st);
        r.choose_task(task_of_key("pickup"));
        r.set_my_controller(Controller::device("gamepad", false));
        r.display = Some(iq_lobby::DisplayPanel::new(GAME, &["Hosta".into()], crate::ui::lobby::display_views(), vec![]));
        let v = r.view();
        assert_eq!((v.task.as_str(), v.task_choose), ("Task: Pickup game", true));
        assert_eq!((v.rows[0].controller.as_str(), v.rows[1].controller.as_str()), ("gamepad: not calibrated", "gamepad"));
        let l = layout(&v);
        let has = |w: Button| l.buttons.iter().any(|b| b.0 == w);
        assert!(has(Button::TaskPrev) && has(Button::TaskNext) && has(Button::Calibrate) && has(Button::Display) && has(Button::Start) && has(Button::Leave));
        let d = l.dialog;
        assert_eq!(d.2, 720.0);
        for (w, b, ..) in &l.buttons {
            assert!(b.0 >= d.0 && b.1 >= d.1 && b.0 + b.2 <= d.0 + d.2 + 0.5 && b.1 + b.3 <= d.1 + d.3 + 0.5, "{w:?} {b:?} in {d:?}");
            assert_eq!(button_at(&v, b.0 + 4.0, b.1 + 4.0), Some(*w));
        }
        let mut g = new_room(&guest_status());
        g.host_task(task_of_key("p_breakaway"));
        g.set_my_controller(Controller::Keyboard);
        g.host_task(task_of_key("match"));
        g.display = Some(iq_lobby::DisplayPanel::new(GAME, &["Joanna".into()], crate::ui::lobby::display_views(), vec![]));
        let gv = g.view();
        assert!(gv.task == "Task: Full match" && !gv.task_choose && gv.calibrate_text.is_empty() && gv.error.starts_with("The host chose another task"));
        let mut pv = v.clone();
        r.display.as_mut().unwrap().open();
        r.display.as_mut().unwrap().step(3, 1);
        pv.display_open = true;
        pv.display_lines = r.display.as_ref().unwrap().lines();
        for (name, view) in [("host", &v), ("guest", &gv), ("display", &pv)] {
            let cv = drawn(view, Vec2::new(1280.0, 720.0));
            let texts = row_texts(&cv);
            if name != "display" {
                assert!(texts.contains(&view.task), "{name}: {texts:?}");
            } else {
                assert!(texts.iter().any(|t| t == "View at the start") && texts.iter().any(|t| t == "Done"), "{texts:?}");
            }
            if let Ok(dir) = std::env::var("ULT_ROOM_DUMP") {
                let items: Vec<serde_json::Value> = cv.items.iter().filter_map(|it| {
                    let c = |c: &Color| { let s = c.to_srgba(); [s.red, s.green, s.blue, s.alpha] };
                    match it {
                        super::super::canvas::Item::Rect { x, y, w, h, c: col } => Some(serde_json::json!({"k": "rect", "x": x, "y": y, "w": w, "h": h, "c": c(col)})),
                        super::super::canvas::Item::Round { x, y, w, h, c: col, r, bc, t } => Some(serde_json::json!({"k": "round", "x": x, "y": y, "w": w, "h": h, "c": c(col), "r": r, "bc": c(bc), "t": t})),
                        super::super::canvas::Item::Text { x, y, w, s, size, c: col, a, b } => Some(serde_json::json!({"k": "text", "x": x, "y": y, "w": w, "s": s, "size": size, "c": c(col), "a": format!("{a:?}"), "b": b})),
                        _ => None,
                    }
                }).collect();
                std::fs::write(format!("{dir}/ultimate_room_{name}.json"), serde_json::to_string(&items).unwrap()).unwrap();
            }
        }
    }

    #[test]
    fn the_controller_changes_only_with_its_labelled_chooser() {
        let mut r = iq_lobby::Room::guest(GAME, iq_lobby::StartRule::HostDecides, "side", &["Player 1", "Player 2"], "Connecting ...");
        r.host_said("win", 0, 1, None);
        r.set_my_controller(iq_lobby::Controller::Keyboard);
        r.words.calibrate = CALIBRATE_PAD.into();
        r.set_pads_here(true);
        r.set_controller_choices(vec![("keys".into(), "Keyboard and mouse".into()), ("Xbox 360 Controller".into(), "Xbox 360 Controller".into())], "keys");
        let v = r.view();
        let l = layout(&v);
        let has = |b: Button| l.buttons.iter().any(|x| x.0 == b);
        assert!(has(Button::CtlStep(-1)) && has(Button::CtlStep(1)) && has(Button::Calibrate), "{:?}", l.buttons.iter().map(|b| b.0).collect::<Vec<_>>());
        assert_eq!(l.buttons.iter().find(|b| b.0 == Button::Calibrate).map(|b| b.2.as_str()), Some(CALIBRATE_PAD));
        let ((t, ..), (label, ..)) = l.ctl_line.clone().expect("the chooser's line");
        assert_eq!((t.as_str(), label.as_str()), ("Controller: Keyboard and mouse", "Change controller:"));
        let (rx, ry, rw, rh) = l.rows[1];
        for k in 0..20 {
            let (x, y) = (rx + rw * k as f32 / 20.0, ry + rh * 0.75);
            assert_eq!(button_at(&v, x, y), None, "the row at ({x}, {y}) is no button");
        }
        let (_, b, _, _) = l.buttons.iter().find(|b| b.0 == Button::CtlStep(1)).cloned().unwrap();
        assert_eq!(button_at(&v, b.0 + b.2 / 2.0, b.1 + b.3 / 2.0), Some(Button::CtlStep(1)));
        assert!(b.0 + b.2 <= l.dialog.0 + l.dialog.2 && b.1 + b.3 <= l.dialog.1 + l.dialog.3);
    }

    #[test]
    fn the_add_link_and_its_panel_are_drawn_inside_the_dialog() {
        let mut st = host_status();
        st.places = places(5, &[Some("Hosta"), Some("Joanna")]);
        st.here = vec![crate::netplay::HereRow { seat: 2, of: 0, name: "Bo".into(), colour: "green".into(), controls: "gamepad".into() }];
        let ts = iq_sgwplay::tailscale::SelfInfo { host: "my-desk".into(), dns: String::new(), addr: "100.101.102.103".into() };
        let mut r = new_room(&st);
        r.addresses = host_addresses(&st, Some(ts));
        r.add_here = Some(iq_lobby::AddHere::new(vec![("pad1".into(), "Gamepad 2".into())], vec!["Monitor 1".into(), "Monitor 2".into()]));
        let v = r.view();
        assert_eq!(v.addresses, "On this local network: 192.168.1.5:47070\nOver Tailscale: 100.101.102.103:47070 (my-desk)");
        assert_eq!(v.rows[2].who, format!("Bo {HERE_MINE}"));
        assert!(v.rows[2].ready);
        assert_eq!((v.add_text.as_str(), v.add_open), (iq_lobby::addhere::LINK, false));
        let l = layout(&v);
        assert!(l.add_link.is_some() && l.add_box.is_none());
        let t = row_texts(&drawn(&v, Vec2::new(1280.0, 720.0)));
        assert!(t.contains(&v.add_text) && !t.iter().any(|s| s == "Add" || s == "Close"), "collapsed: {t:?}");
        assert_eq!(button_at(&v, l.add_link.unwrap().0 .0 + 3.0, l.add_link.unwrap().0 .1 + 3.0), Some(Button::AddToggle));
        r.add_toggle();
        let v = r.view();
        let l = layout(&v);
        let d = l.dialog;
        let panel = l.add_box.expect("the panel");
        assert!(panel.0 >= d.0 && panel.0 + panel.2 <= d.0 + d.2 && panel.1 + panel.3 <= l.buttons.iter().find(|b| b.0 == Button::Start).unwrap().1 .1, "{panel:?} in {d:?}");
        for w in [Button::AddStep(0, -1), Button::AddStep(0, 1), Button::AddStep(1, -1), Button::AddStep(1, 1), Button::AddName, Button::AddConfirm] {
            let b = l.buttons.iter().find(|b| b.0 == w).unwrap_or_else(|| panic!("{w:?}")).1;
            assert!(b.0 >= panel.0 && b.0 + b.2 <= panel.0 + panel.2 && b.1 >= panel.1 && b.1 + b.3 <= panel.1 + panel.3, "{w:?} {b:?} in {panel:?}");
            assert_eq!(button_at(&v, b.0 + 3.0, b.1 + 3.0), Some(w));
        }
        let t = row_texts(&drawn(&v, Vec2::new(1280.0, 720.0)));
        for want in ["Played with", "Gamepad 2", "Monitor", "Monitor 2", "Name", "Add", "Close"] {
            assert!(t.iter().any(|s| s == want), "{want}: {t:?}");
        }
        st.places = places(8, &[Some("Hosta"), Some("Joanna")]);
        let mut r = new_room(&st);
        r.addresses = host_addresses(&st, Some(iq_sgwplay::tailscale::SelfInfo { host: "my-desk".into(), dns: String::new(), addr: "100.101.102.103".into() }));
        r.choose_task(task_of_key("p_breakaway"));
        r.display = Some(iq_lobby::DisplayPanel::new(GAME, &["Hosta".into()], crate::ui::lobby::display_views(), vec![]));
        r.add_here = Some(iq_lobby::AddHere::new(vec![("pad1".into(), "Gamepad 2".into())], vec!["Monitor 1".into(), "Monitor 2".into()]));
        r.add_toggle();
        let v = r.view();
        let l = layout(&v);
        let d = l.dialog;
        assert!(d.1 >= 0.0 && d.1 + d.3 <= DESIGN.y, "{d:?}");
        let panel = l.add_box.unwrap();
        let top_button = l.buttons.iter().filter(|b| matches!(b.0, Button::Start | Button::Leave | Button::Display)).map(|b| b.1 .1).fold(f32::MAX, f32::min);
        assert!(panel.1 + panel.3 <= top_button, "{panel:?} above the buttons at {top_button}");
        let last = *l.rows.last().unwrap();
        assert!(last.1 + last.3 <= panel.1);
    }

    #[test]
    fn addresses_say_what_they_are() {
        assert_eq!(what("192.168.1.5"), "local network");
        assert_eq!(what("100.101.102.103"), "Tailscale");
        assert_eq!(what("100.20.1.1"), "local network");
        assert_eq!(what("10.0.0.2"), "local network");
    }
}
