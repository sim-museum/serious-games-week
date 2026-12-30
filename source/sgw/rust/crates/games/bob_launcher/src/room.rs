// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use std::net::UdpSocket;
use std::sync::atomic::Ordering;

use iq_lobby::{Controller, DisplayPanel, Member, Room, RoomView, Rgb, StartRule, Task};
use iq_sgwplay::seats::Plan;

use crate::app::{start_game, App};

pub const TITLE: &str = bob::TITLE;
pub const LEFT: &str = "You left the waiting room.";
pub const READY_ROOM: &str = "Players appear in the Ready Room after the game starts.";
pub const SEAT_LIST: &str = "Each pilot flies for the side of the seat; the aircraft are taken in the game's seat list.";
pub const ENDED: &str = "Not joined. Leave goes back to the menu, where Join a Game tries again.";
pub const NO_PLACE: &str = "No place for you: every seat of the host's mission is taken. Ask the host to choose a mission with more seats (Leave, then join again).";
pub const SEAT_TAKEN: &str = "That seat is taken: another pilot was first. Click a free one.";

pub fn task_of_game(st: &crate::model::State, g: bob::MpGame) -> Task {
    let title = |i: u32| st.missions.iter().find(|m| m.idx == i).map_or_else(|| format!("mission {i}"), |m| format!("{}: {}", m.family, m.title));
    let host = if st.mp_side() == 1 { "Luftwaffe" } else { "RAF" };
    match g {
        bob::MpGame::Quick(i) => match bob::mp_side_rule(i) {
            bob::MpSideRule::Opposite => one_on_one_task(host),
            bob::MpSideRule::Same => Task::new(&format!("Quick mission: {}", title(i)), &format!("Every pilot flies for the {host} with the host (this mission has no aircraft of the other side to fly)")),
            bob::MpSideRule::Any => {
                let ac = bob::mp_quick_aircraft(i).map(|(r, l)| format!("RAF {r}; Luftwaffe {l}. ")).unwrap_or_default();
                Task::new(&format!("Quick mission: {}", title(i)), &format!("{ac}The host flies for the {host}; each pilot takes a seat of either side, many may take the same side; the computer flies the rest"))
            }
        },
        bob::MpGame::Campaign(p) => Task::new(&format!("Campaign: {} phase", bob::CAMPAIGN_PHASES[p.min(3) as usize]), "Flown together from the host's campaign"),
    }
}

pub fn one_on_one_task(host_side: &str) -> Task {
    Task::new(
        "One on One over the cliffs of Dover",
        &format!("Spitfire (RAF) against Bf 109 (Luftwaffe), one pilot a side; the computer flies a side nobody takes. The host flies for the {host_side}"),
    )
}

pub fn games(st: &crate::model::State) -> Vec<bob::MpGame> {
    bob::MP_QUICK.iter().map(|q| bob::MpGame::Quick(q.0)).chain((0..bob::CAMPAIGN_PHASES.len() as u8).map(bob::MpGame::Campaign)).filter(|g| st.mp_game_fits(*g)).collect()
}

pub fn step_task(a: &mut App, d: i32) {
    let Some(r) = a.room.as_mut().filter(|r| r.is_host && !r.started()) else { return };
    let all = games(&a.st);
    r.tasks = all.iter().map(|g| task_of_game(&a.st, *g).name).collect();
    r.task = task_of_game(&a.st, a.st.mp_game());
    let Some(i) = r.step_task(d) else { return };
    a.st.store.conf.mp_game = all[i].env_value();
    a.st.save();
}

pub fn my_controller(a: &App) -> Controller {
    let dev = a.st.plan.as_ref().and_then(|p| if p.mode == "join" { p.seats.iter().find(|s| s.kind == "here").or(p.seats.first()) } else { p.main_seat() }).map(|s| s.device.clone()).unwrap_or_default();
    if dev == iq_sgwplay::seats::KEYBOARD || a.st.joys.is_empty() {
        return Controller::Keyboard;
    }
    Controller::device("joystick", crate::controls::calibration(&a.st.store.dir).ok())
}

pub fn calibrate(a: &mut App) {
    let under = a.st.screen;
    a.st.controls = Some(crate::controls::open(&a.st.store.dir));
    a.st.set_screen(crate::model::Screen::Controls);
    a.st.controls_return = Some(under);
    a.room_cal = true;
}

pub fn display(a: &mut App, what: &str, row: i32, d: i32) {
    let Some(p) = a.room.as_mut().and_then(|r| r.display.as_mut()) else { return };
    match what {
        "open" => p.open(),
        "step" => p.step(row.max(0) as usize, d),
        "move" => p.move_row(d),
        _ => {
            p.close();
            let disp = p.display.clone();
            a.st.store.prefs.0.insert("gfx_fullscreen".into(), if disp.full { "1" } else { "0" }.into());
            let size = disp.size.map(|(w, h)| format!("{w}x{h}")).filter(|v| crate::settings::game_size_offered(v)).unwrap_or_else(|| "desktop".into());
            a.st.store.prefs.0.insert(crate::settings::GAME_SIZE.into(), size);
            a.st.save();
        }
    }
}

fn plus(a: &mut App, guest_lines: Option<&[String]>) {
    let task = task_of_game(&a.st, a.st.mp_game());
    let ctl = my_controller(a);
    let names: Vec<String> = games(&a.st).iter().map(|g| task_of_game(&a.st, *g).name).collect();
    let me = a.st.plan.as_ref().map(|p| pilots_here(p)[0].0.clone()).unwrap_or_default();
    let full = a.st.store.prefs.get("gfx_fullscreen") == "1";
    let size = shown(a.st.store.prefs.get(crate::settings::GAME_SIZE));
    let Some(r) = a.room.as_mut() else { return };
    if r.is_host {
        r.tasks = names;
        r.words.task_hint = "the arrows choose the game; click a free seat to change your side".into();
        r.choose_task(task);
    } else if let Some(t) = guest_lines.and_then(task_from_lines) {
        r.host_task(t);
    }
    r.set_my_controller(ctl);
    if r.display.is_none() {
        let mut p = DisplayPanel::new(TITLE, &[me], vec![], vec![]);
        p.no_text = true;
        p.display.full = full;
        p.display.size = size;
        r.display = Some(p);
    }
}

fn shown(v: &str) -> Option<(u32, u32)> {
    let (w, h) = v.split_once('x')?;
    Some((w.parse().ok()?, h.parse().ok()?))
}

pub fn task_from_lines(lines: &[String]) -> Option<Task> {
    let one = lines.iter().any(|l| l.starts_with("One on One"));
    let side = lines.iter().find_map(|l| l.strip_prefix("The host flies for the ")).unwrap_or("RAF").to_string();
    for l in lines {
        if let Some(t) = l.strip_prefix(&format!("{}: ", crate::model::MP_KINDS[0])) {
            return Some(if one { one_on_one_task(&side) } else { Task::new(&format!("Quick mission: {t}"), &format!("The host flies for the {side}")) });
        }
        if let Some(t) = l.strip_prefix(&format!("{}: ", crate::model::MP_KINDS[1])) {
            return Some(Task::new(&format!("Campaign: {t}"), "Flown together from the host's campaign"));
        }
    }
    None
}

fn seat_name(k: usize) -> String {
    format!("Pilot {}", k + 1)
}

fn colour_of(key: &str) -> Option<Rgb> {
    iq_sgwplay::seats::colour_rgb(key)
}

pub fn pilots_here(plan: &Plan) -> Vec<(String, Option<Rgb>)> {
    let main = plan.main_seat();
    let mut v: Vec<(String, Option<Rgb>)> = vec![];
    if let Some(m) = main {
        let name = if m.name.trim().is_empty() { plan.name.clone() } else { m.name.clone() };
        v.push((name, colour_of(&m.colour).or_else(|| colour_of(&plan.colour))));
    }
    for s in plan.here().into_iter().chain(plan.extra.iter()) {
        if main.is_some_and(|m| std::ptr::eq(m, s)) || s.name.trim().is_empty() {
            continue;
        }
        v.push((s.name.clone(), colour_of(&s.colour)));
    }
    if v.is_empty() {
        v.push((if plan.name.trim().is_empty() { "You".into() } else { plan.name.clone() }, colour_of(&plan.colour)));
    }
    v
}

pub fn join_target_of(plan: &Plan) -> (String, i64) {
    join_target(plan)
}

pub fn my_pilot(plan: &Plan) -> (String, String) {
    let main = plan.main_seat();
    let name = main.map(|m| m.name.clone()).filter(|n| !n.trim().is_empty()).unwrap_or_else(|| plan.name.clone());
    let colour = main.map(|m| m.colour.clone()).filter(|c| !c.is_empty()).unwrap_or_else(|| plan.colour.clone());
    (name, colour)
}

fn join_target(plan: &Plan) -> (String, i64) {
    let a = plan.address.trim();
    match a.rsplit_once(':') {
        Some((h, p)) if p.parse::<i64>().is_ok() => (h.to_string(), p.parse().unwrap()),
        _ => (a.to_string(), if plan.port > 0 { plan.port } else { bob::BOB_PORT }),
    }
}

pub fn player_words(r: &mut Room, pad: bool) {
    use iq_sgwplay::controls::with_keys;
    r.on_pad = pad;
    let w = &mut r.words;
    w.start = with_keys("Start Game", "Enter", "A", pad);
    w.cancel = with_keys("Back", "Esc", "B", pad);
    let waiting = !r.is_host && !r.connected && r.target.is_some();
    w.leave = with_keys(if waiting { "Cancel" } else { "Leave" }, "Esc", "B", pad);
}

fn words(r: &mut Room) {
    player_words(r, false);
    let w = &mut r.words;
    w.guest_head = "The host sets the game. It starts here by itself when the host presses Start Game.".into();
    w.free_host = "free: the computer flies it if left empty".into();
    w.free_guest = "free: click to take this seat".into();
}

pub fn host_room(plan: &Plan, port: i64, settings: &[String]) -> Room {
    let pilots = pilots_here(plan);
    let seats: Vec<String> = (0..pilots.len()).map(seat_name).collect();
    let seat_refs: Vec<&str> = seats.iter().map(|s| s.as_str()).collect();
    let addresses = if plan.mode == "host" { iq_sgwplay::browser::room_addresses() } else { vec![] };
    let mut r = Room::host(TITLE, StartRule::HostDecides, &pilots[0].0, &seat_refs, 0, pilots[0].1, port.clamp(1, 65535) as u16, addresses);
    for (k, (n, c)) in pilots.iter().enumerate().skip(1) {
        r.set_member(k, Some(Member::person(n, *c)));
    }
    r.settings = settings_box(true, settings);
    words(&mut r);
    r
}

pub fn guest_room(plan: &Plan) -> Room {
    let pilots = pilots_here(plan);
    let seats: Vec<String> = (0..pilots.len() + 1).map(seat_name).collect();
    let seat_refs: Vec<&str> = seats.iter().map(|s| s.as_str()).collect();
    let (host, port) = join_target(plan);
    let mut r = Room::guest(TITLE, StartRule::HostDecides, &pilots[0].0, &seat_refs, "");
    r.target = Some(format!("{host}:{port}"));
    r.me = Some(1);
    for (k, (n, c)) in pilots.iter().enumerate() {
        r.set_member(k + 1, Some(Member::person(n, *c)));
    }
    r.settings = settings_box(false, &[]);
    words(&mut r);
    r
}

fn settings_box(host: bool, lines: &[String]) -> Vec<String> {
    let mut v = vec![if host { "Set by the host (you):".to_string() } else { "Set by the host:".to_string() }];
    if lines.is_empty() {
        v.push("(shown once the host's game is heard on the network)".into());
    }
    let diff: Vec<&str> = lines.iter().filter_map(|l| l.strip_prefix("Difficulty: ")).collect();
    for l in lines {
        if l.starts_with("Aids: ") {
            continue;
        }
        if l.starts_with("Game: ") || l.starts_with("The host flies for the ") || l.starts_with("One on One") || crate::model::MP_KINDS.iter().any(|k| l.starts_with(&format!("{k}: "))) {
            continue;
        }
        if !l.starts_with("Difficulty: ") {
            v.push(l.clone());
        } else if l.strip_prefix("Difficulty: ") == diff.first().copied() {
            v.push(format!("Difficulty: {}", diff.join("; ")));
        }
    }
    v
}

fn host_seat_room(a: &App, defs: &[crate::roomnet::SeatDef]) -> Option<Room> {
    let plan = a.st.plan.as_ref()?;
    let labels: Vec<&str> = defs.iter().map(|d| d.label.as_str()).collect();
    let pilots = pilots_here(plan);
    let addresses = if a.st.plan_hosts() { iq_sgwplay::browser::room_addresses() } else { vec![] };
    let mut r = Room::host(TITLE, StartRule::HostDecides, &pilots[0].0, &labels, 0, pilots[0].1, a.st.plan_port().clamp(1, 65535) as u16, addresses);
    r.who = vec![None; defs.len()];
    r.pick_seats = true;
    r.host_picks = true;
    words(&mut r);
    Some(r)
}

fn seat_rows(r: &mut Room, holders: &[(String, String, i64)], here: &[(String, Option<Rgb>)], me: Option<usize>, host_name: &str) {
    r.who = holders
        .iter()
        .map(|(who, colour, _)| {
            (!who.is_empty()).then(|| {
                let c = iq_sgwplay::seats::colour_rgb(colour).or_else(|| here.iter().find(|h| &h.0 == who).and_then(|h| h.1));
                Member::person(who, c)
            })
        })
        .collect();
    r.host_seat = holders.iter().position(|(w, _, id)| *id == 0 && w == host_name);
    r.me = me;
}

fn host_holders(a: &App) -> Vec<(crate::roomnet::Holder, u8)> {
    let Some(plan) = a.st.plan.as_ref() else { return vec![] };
    let mut v = vec![(crate::roomnet::Holder { id: 0, name: pilots_here(plan)[0].0.clone(), colour: String::new() }, a.st.mp_side())];
    for (i, name) in a.st.mp_others_here().iter().enumerate() {
        if let Some(side) = a.st.mp_side_flown_of(i) {
            v.push((crate::roomnet::Holder { id: 0, name: name.clone(), colour: String::new() }, side));
        }
    }
    v
}

fn seat_list(r: &Room) -> bool {
    r.seats.first().is_some_and(|s| s.starts_with("RAF ") || s.starts_with("Luftwaffe "))
}

fn status(r: &Room, local: bool) -> String {
    if r.is_host && seat_list(r) && local {
        format!("{} of {} seats taken. Start Game opens a window for each pilot here.", r.people(), r.seats.len())
    } else if r.is_host && seat_list(r) {
        let listed = if r.announcing() { "Listed in the lobbies on this local network (Join a Game)." } else { "Not listed in the lobbies: give the others an address above." };
        format!("{listed} {} of {} seats taken.", r.people(), r.seats.len())
    } else if !r.is_host && r.connected && r.pick_seats {
        match r.me {
            Some(s) => format!("Your seat: {}. Waiting for the host to start. {SEAT_LIST}", r.seats[s]),
            None if r.who.iter().all(|w| w.is_some()) => NO_PLACE.into(),
            None => "Click a free seat to take it. The host starts the game.".into(),
        }
    } else if r.is_host {
        let listed = if r.announcing() {
            "Listed in the lobbies on this local network (Join a Game)."
        } else {
            "Not listed in the lobbies: give the others an address above."
        };
        format!("{listed} {READY_ROOM}")
    } else if r.connected {
        format!("Waiting for the host to start. {READY_ROOM}")
    } else {
        format!("Waiting for the host to start: looking for the game at {} ...", r.target.clone().unwrap_or_default())
    }
}

pub fn view(a: &App) -> Option<RoomView> {
    if a.room_cal {
        return None;
    }
    let r = a.room.as_ref()?;
    let mut r = r.clone();
    if a.st.plan.as_ref().is_some_and(|p| p.here().len() + p.extra.len() < bob::MAX_COPIES) {
        r.add_here = Some(a.room_add.clone());
    }
    let r = &r;
    let mut v = r.view();
    if r.is_host && !a.st.plan_hosts() {
        v.head = "The pilots at this computer. Click a free seat of the other side to fly for it.".into();
    } else if r.is_host {
        v.head = format!("Hosting on port {}. Players on this local network see this game in their lobby under Join a Game. Others join at:", r.port);
    }
    Some(v)
}

fn add_devices(a: &mut App) -> Vec<(String, String)> {
    let taken: Vec<String> = a.st.plan.as_ref().map(|p| p.here().into_iter().chain(p.extra.iter()).map(|s| s.device.clone()).collect()).unwrap_or_default();
    let devs = a.source.devices();
    let pads: Vec<iq_pad::dev::PadInfo> = devs.iter().map(|d| d.0.clone()).collect();
    let mut out = vec![];
    for (k, (p, kind)) in devs.iter().enumerate() {
        if !iq_pad::kind::offered(*kind, true) {
            continue;
        }
        let id = iq_pad::seat::stable_id(&mut *a.source, &p.path);
        if !taken.contains(&id) && !taken.contains(&p.path) {
            out.push((id, iq_pad::dev::label(k, &pads)));
        }
    }
    out
}

pub fn add_toggle(a: &mut App) {
    let devs = add_devices(a);
    a.room_add.set_devices(devs);
    a.room_add.toggle();
}

pub fn add_step(a: &mut App, which: i32, d: i32) {
    a.room_add.step(which, d);
}

pub fn add_name(a: &mut App, text: &str) {
    a.room_add.set_name(text);
}

pub fn add_confirm(a: &mut App) {
    let Some(req) = a.room_add.confirm() else { return };
    let Some(plan) = a.st.plan.as_mut() else { return };
    let rules = iq_sgwplay::seats::require_names(iq_sgwplay::seats::Rules::new("bob", TITLE, &["Pilot 1", "Pilot 2", "Pilot 3", "Pilot 4"], 0));
    let taken = iq_sgwplay::seats::colours_taken(plan, &rules, &[]);
    let colour = iq_sgwplay::seats::free_colour(&taken).unwrap_or("").to_string();
    if plan.add_local(&req.device, req.screen, &req.name, &colour).is_none() {
        a.room_add.failed("No place is open for another pilot.");
        return;
    }
    a.room_add.note = format!("{} ({}) flies from a window of their own on {} when the game starts.", req.name, req.device_label, a.room_add.screen_text());
    a.room = None;
    a.room_host_net = None;
    a.room_shut = false;
}

fn ear() -> Option<UdpSocket> {
    let port = std::env::var("SGW_BEACON_PORT").ok().and_then(|v| v.trim().parse().ok()).unwrap_or(iq_sgwplay::beacon::PORT);
    let s = iq_sgwplay::browser::shared_bind(port).ok()?;
    s.set_nonblocking(true).ok()?;
    Some(s)
}

pub fn hosts_beacon(data: &[u8], from: &str, host: &str, port: i64) -> Option<(String, Vec<String>, String)> {
    let v: serde_json::Value = serde_json::from_slice(data).ok()?;
    let m = v.as_object()?;
    if m.get("game").and_then(|g| g.as_str()) != Some(bob::GAME) || m.get("port").and_then(|p| p.as_i64()) != Some(port) {
        return None;
    }
    let from = from.strip_prefix("::ffff:").unwrap_or(from);
    let here: Vec<String> = iq_sgwplay::browser::addresses().into_iter().map(|a| a.0).collect();
    let local = |a: &str| a == "127.0.0.1" || a == "localhost" || here.iter().any(|h| h == a);
    if from != host && !(local(from) && local(host)) {
        return None;
    }
    let name = m.get("name").and_then(|n| n.as_str()).unwrap_or("").to_string();
    let settings = m.get("settings").and_then(|s| s.as_array()).map(|a| a.iter().filter_map(|l| l.as_str().map(String::from)).collect()).unwrap_or_default();
    let release = m.get("release").and_then(|r| r.as_str()).unwrap_or("").to_string();
    Some((name, settings, release))
}

pub fn tick(a: &mut App) -> bool {
    let before = view(a);
    let hosting = !a.cfg.guest && a.st.plan_chooses_game();
    let local = !a.st.plan_hosts();
    let joining = !a.cfg.guest && a.st.plan.as_ref().is_some_and(|p| p.mode == "join");
    let settings = a.st.mp_settings();
    if let Ok(mut s) = a.beacon_settings.lock() {
        s.clone_from(&settings);
    }
    if hosting {
        let defs = if a.st.plan_chooses_game() { crate::roomnet::seat_defs(a.st.mp_game(), a.st.mp_side()) } else { None };
        if a.game.is_some() || a.room_shut {
            a.room = None;
        } else if a.room.is_none() {
            a.room = match &defs {
                Some(d) => host_seat_room(a, d),
                None => a.st.plan.as_ref().map(|p| host_room(p, a.st.plan_port(), &settings)),
            };
        }
        if a.room.is_none() || defs.is_none() {
            a.room_host_net = None;
        } else if let Some(d) = defs {
            if a.room_host_net.as_ref().is_none_or(|n| n.defs != d) {
                let pw = a.st.plan.as_ref().map(|p| p.password.clone()).unwrap_or_default();
                let port = a.st.plan_port().clamp(1, 65535) as u16;
                a.room_host_net = None;
                a.room_host_net = match crate::roomnet::RoomHost::open(port, &pw, d.clone(), host_holders(a)) {
                    Ok(n) => Some(n),
                    Err(e) => {
                        if let Some(r) = a.room.as_mut() {
                            r.note = format!("Cannot listen on port {port} for the seat list: {e}.");
                        }
                        None
                    }
                };
                if a.room.as_ref().is_some_and(|r| r.seats.len() != d.len()) {
                    if let Some(new) = host_seat_room(a, &d) {
                        a.room = Some(new);
                    }
                }
            }
            let holders_here = host_holders(a);
            if let (Some(n), Some(r)) = (a.room_host_net.as_mut(), a.room.as_mut()) {
                n.host = holders_here;
                n.tick();
                let holders: Vec<(String, String, i64)> = n.seats.iter().map(|h| h.as_ref().map_or((String::new(), String::new(), -1), |h| (h.name.clone(), h.colour.clone(), h.id as i64))).collect();
                a.room_pilots = holders.iter().filter(|h| h.2 >= 0 && !h.0.is_empty()).map(|h| (h.0.clone(), h.1.clone())).collect();
                let here = a.st.plan.as_ref().map(pilots_here).unwrap_or_default();
                let host = n.host_name.clone();
                let me = holders.iter().position(|(w, _, id)| *id == 0 && *w == host);
                seat_rows(r, &holders, &here, me, &host);
                for why in std::mem::take(&mut n.refused) {
                    r.left(None, &why);
                }
            }
        }
        let listed = a.beacon.is_some();
        if let Some(r) = a.room.as_mut() {
            r.settings = if seat_list(r) { vec![] } else { settings_box(true, &settings) };
            r.set_announce(listed);
        }
        plus(a, None);
    } else if joining {
        let waiting = a.game.as_ref().is_some_and(|g| g.waiting.load(Ordering::Relaxed));
        let refused = a.room_password.clone().filter(|_| a.game.is_none() && !a.room_shut);
        if let Some(why) = refused {
            if !a.room.as_ref().is_some_and(|r| r.asking_password()) {
                a.room = a.st.plan.as_ref().map(|p| {
                    let mut r = guest_room(p);
                    r.ask_password(&why);
                    r
                });
            }
            a.room_ear = None;
        } else if let Some(why) = a.room_end.clone().filter(|_| a.game.is_none() && !a.room_shut) {
            if a.room.as_ref().is_none_or(|r| r.note != why) {
                a.room = a.st.plan.as_ref().map(|p| {
                    let mut r = guest_room(p);
                    r.note = why.clone();
                    r.words.leave = iq_sgwplay::controls::with_keys("Leave", "Esc", "B", false);
                    r
                });
            }
            a.room_ear = None;
            a.room_guest_net = None;
        } else if !waiting || a.room_shut {
            a.room = None;
            a.room_ear = None;
            if let Some(g) = a.room_guest_net.take() {
                if a.room_shut {
                    g.leave();
                }
            }
        } else if a.room.is_none() {
            a.room = a.st.plan.as_ref().map(guest_room);
            a.room_ear = ear();
        }
        if waiting && !a.room_shut && a.room.as_ref().is_some_and(|r| !r.asking_password()) {
            guest_seats(a);
        }
        let target = a.st.plan.as_ref().map(join_target);
        let mut rule = None;
        if let (Some(r), Some(s), Some((host, port))) = (a.room.as_mut(), a.room_ear.as_ref(), target) {
            let mut buf = vec![0u8; 65535];
            while let Ok((n, from)) = s.recv_from(&mut buf) {
                if let Some((name, lines, release)) = hosts_beacon(&buf[..n], &from.ip().to_string(), &host, port) {
                    if let Err(e) = iq_common::release::check(&iq_common::release::version(), Some(&release), Some(from.ip())) {
                        r.left(None, &e);
                        continue;
                    }
                    if !name.is_empty() {
                        r.set_member(0, Some(Member::person(&name, None)));
                    }
                    r.host_seat = Some(0);
                    r.set_connected(true);
                    if let Some(off) = crate::aids::rule_in(&lines) {
                        rule = Some(off);
                    }
                    if !lines.is_empty() {
                        r.settings = settings_box(false, &lines);
                        if let Some(t) = task_from_lines(&lines) {
                            r.host_task(t);
                        }
                    }
                }
            }
        }
        if let Some(off) = rule {
            a.st.aids_off = off;
        }
    } else {
        a.room = None;
    }
    if a.room_cal && a.st.screen != crate::model::Screen::Controls {
        a.room_cal = false;
    }
    if !hosting && a.room.is_some() {
        plus(a, None);
    }
    if let Some(r) = a.room.as_mut() {
        r.status_line = Some(if a.room_end.is_some() && !r.is_host { ENDED.to_string() } else { status(r, local) });
    }
    joiner_wait(a);
    view(a) != before
}

fn joiner_wait(a: &mut App) {
    let Some(g) = a.game.as_ref().filter(|g| g.waiting.load(Ordering::Relaxed)) else { return };
    let Some(r) = a.room.as_mut().filter(|r| !r.is_host) else { return };
    player_words(r, r.on_pad);
    if r.connected {
        g.join.host_heard();
    } else if !r.asking_password() {
        let addr = r.target.clone().unwrap_or_default();
        r.status_line = Some(crate::joinwait::waiting_text(&addr, g.join.started.elapsed()));
    }
}

fn guest_seats(a: &mut App) {
    let Some(plan) = a.st.plan.clone() else { return };
    if a.room_guest_net.is_none() {
        let (host, port) = join_target(&plan);
        let main = plan.main_seat();
        let name = main.map(|m| m.name.clone()).filter(|n| !n.trim().is_empty()).unwrap_or_else(|| plan.name.clone());
        let colour = main.map(|m| m.colour.clone()).filter(|c| !c.is_empty()).unwrap_or_else(|| plan.colour.clone());
        a.room_guest_net = crate::roomnet::RoomGuest::open(&host, port.clamp(1, 65535) as u16, &name, &colour, a.st.mp_side(), &plan.password).ok();
    }
    let Some(got) = a.room_guest_net.as_mut().and_then(|g| g.tick()) else { return };
    let Some(r) = a.room.as_mut() else { return };
    match got {
        crate::roomnet::Got::Refused(why) => {
            a.room_guest_net = None;
            if iq_sgwplay::joinauth::is_password_refusal(&why) {
                a.room_password = Some(why.clone());
                r.ask_password(&why);
                if let Some(g) = &a.game {
                    g.watch.stop();
                }
            } else {
                r.note = why;
            }
        }
        crate::roomnet::Got::Room(h) => {
            let labels: Vec<String> = h.seats.iter().map(|s| s.0.clone()).collect();
            if r.seats != labels {
                r.seats = labels;
            }
            let holders: Vec<(String, String, i64)> = h.seats.iter().map(|s| (s.2.clone(), s.3.clone(), s.4)).collect();
            let here = pilots_here(&plan);
            seat_rows(r, &holders, &here, h.you, &h.host);
            r.pick_seats = true;
            r.set_connected(true);
            r.words.guest_head = "The host sets the game. Click a free seat to take it; the game starts here by itself when the host presses Start Game.".into();
            if h.told {
                r.note = SEAT_TAKEN.into();
            } else if r.note == SEAT_TAKEN {
                r.note.clear();
            }
            if h.state == "closed" {
                r.left(None, "The host has closed the game");
            }
            *a.cfg.room_side.lock().unwrap_or_else(|e| e.into_inner()) = h.you.and_then(|y| h.seats.get(y)).map(|s| s.1);
        }
    }
}

pub fn seat_clicked(a: &mut App, row: usize) {
    let host_side = a.room.as_ref().filter(|r| r.is_host && seat_list(r) && r.who.get(row).is_some_and(|w| w.is_none())).and_then(|r| r.seats.get(row)).map(|l| u8::from(l.starts_with("Luftwaffe ")));
    if let Some(side) = host_side {
        if side != a.st.mp_side() {
            a.st.store.conf.mp_side = if side == 1 { "luftwaffe" } else { "raf" }.into();
            a.st.save();
        }
        return;
    }
    let free = a.room.as_ref().is_some_and(|r| !r.is_host && r.who.get(row).is_some_and(|w| w.is_none()));
    if let Some(g) = a.room_guest_net.as_mut().filter(|_| free) {
        g.want = Some(row);
        g.now();
    }
}

pub fn start(a: &mut App) {
    let Some(r) = a.room.as_mut() else { return };
    if !r.is_host || r.start().is_err() {
        return;
    }
    let mut expect = vec![];
    if let Some(mut n) = a.room_host_net.take() {
        expect = n.joiner_names();
        n.tell("go");
    }
    let mut l = a.st.mp_launch();
    if !expect.is_empty() {
        l.env.push(("BOB_MP_EXPECT_NET".into(), expect.join(",")));
    }
    start_game(a, l);
    a.room = None;
}

pub fn password_retry(a: &mut App, password: &str) {
    if a.game.is_some() || !a.room.as_mut().is_some_and(|r| r.password_retry().is_some()) {
        return;
    }
    for p in [a.st.plan.as_mut(), a.cfg.plan.as_mut()].into_iter().flatten() {
        p.password = password.trim().to_string();
    }
    a.room_password = None;
    a.room = None;
    a.room_guest_net = None;
    let l = a.st.mp_launch();
    start_game(a, l);
    tick(a);
}

pub fn back(a: &mut App) {
    a.room_password = None;
    if let Some(n) = a.room_host_net.as_mut() {
        n.tell("closed");
    }
    a.room_host_net = None;
    if let Some(g) = a.room_guest_net.take() {
        g.leave();
    }
    a.room_end = None;
    let Some(r) = a.room.take() else { return };
    a.room_shut = true;
    a.room_ear = None;
    if !r.is_host {
        if let Some(g) = &a.game {
            g.watch.stop();
        }
    }
    if !a.cfg.guest && a.st.plan_is_multiplayer() {
        a.st.cmd = Some(crate::model::Cmd::Quit);
    }
}

pub fn press(a: &mut App, name: &str) -> bool {
    if a.room.is_none() {
        return false;
    }
    match name {
        "a" => start(a),
        "b" => back(a),
        _ => {}
    }
    true
}
