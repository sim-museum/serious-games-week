// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use std::time::{Duration, Instant};

use iq_sgwplay::browser::{Browser, FoundGame, addresses_from};
use iq_sgwplay::lobby::{Focus, LobbyModel, Outcome};
use iq_sgwplay::pads::{InjectedPads, PadSource, PadTracker};
use iq_sgwplay::seats::{KEYBOARD, Rules, default_plan};

fn own_home() {
    let h = std::env::temp_dir().join(format!("iq_sgwplay_lobby_test_{}", std::process::id()));
    std::fs::create_dir_all(&h).unwrap();
    unsafe {
        std::env::set_var("HOME", &h);
        std::env::set_var("XDG_CONFIG_HOME", h.join(".config"));
    }
}

fn rules() -> Rules {
    Rules { max_here: 2, layout: "shared".into(), ..Rules::new("kramnikchess", "Kramnik chess", &["White", "Black"], 47810) }
}

fn model(src: &mut InjectedPads) -> LobbyModel {
    own_home();
    let r = rules();
    let plan = default_plan(&r);
    LobbyModel::new(r, Some(plan), "Dan", src.pads(), 1)
}

fn pump(src: &mut InjectedPads, m: &mut LobbyModel, now: Instant) -> Outcome {
    let mut out = Outcome::None;
    for e in src.poll(now) {
        let o = m.pad_pressed(&e.pad, &e.name, e.repeat);
        if o != Outcome::None {
            out = o;
        }
    }
    out
}

#[test]
fn two_pads_join_with_a_and_start() {
    let mut src = InjectedPads::new();
    src.plug("padA", "Pad one");
    src.plug("padB", "Pad two");
    let mut m = model(&mut src);
    assert_eq!(m.plan.seats[0].device, KEYBOARD, "the keyboard player is always place 1");
    m.set_who(0, 0);
    assert_eq!(m.plan.seats[0].kind, "ai");
    let now = Instant::now();
    src.press("padA", "a");
    pump(&mut src, &mut m, now);
    assert_eq!((m.plan.seats[0].kind.as_str(), m.plan.seats[0].device.as_str()), ("here", "padA"));
    assert!(m.pad_seen.contains("Pad one pressed A"), "{}", m.pad_seen);
    src.press("padB", "a");
    pump(&mut src, &mut m, now);
    assert_eq!((m.plan.seats[1].kind.as_str(), m.plan.seats[1].device.as_str()), ("here", "padB"));
    src.press("padA", "x");
    pump(&mut src, &mut m, now);
    assert!(m.pad_seen.contains("(it plays White)"), "{}", m.pad_seen);
    let v = m.view();
    assert_eq!((v.rows[0].colour, v.rows[1].colour), ((0xf2, 0xf2, 0xf2), (0x33, 0x33, 0x33)), "each seat has its colour: chess's White and Black");
    assert!(v.rows[0].pad && v.rows[1].pad);
    assert!(v.ok_enabled, "{}", v.trouble);
    src.press("padB", "start");
    assert_eq!(pump(&mut src, &mut m, now), Outcome::Accept);
    let plan = m.accepted.clone().expect("a plan");
    assert_eq!(plan.mode, "local");
    assert_eq!(plan.here().iter().map(|s| s.device.as_str()).collect::<Vec<_>>(), ["padA", "padB"]);
}

#[test]
fn a_pad_drives_the_lobby_once_seated() {
    let mut src = InjectedPads::new();
    src.plug("padA", "Pad one");
    let mut m = model(&mut src);
    let now = Instant::now();
    src.press("padA", "a");
    pump(&mut src, &mut m, now);
    assert_eq!(m.plan.seats[1].device, "padA");
    assert_eq!(m.mode_key(), "local");
    src.press("padA", "left");
    pump(&mut src, &mut m, now);
    assert_eq!(m.mode_key(), "host");
    assert_eq!((m.host_seat(), m.others(), m.max_others()), (0, 1, 1));
    assert_eq!(m.plan.seats[1].kind, "net");
    assert_eq!(m.stops(), vec![Focus::Mode, Focus::Who(0), Focus::Layout, Focus::Buttons]);
    src.press("padA", "down");
    pump(&mut src, &mut m, now);
    assert_eq!(m.focus, Focus::Who(0));
    m.nav("right");
    assert_eq!((m.host_seat(), m.focus), (1, Focus::Who(1)));
    assert_eq!((m.plan.seats[0].kind.as_str(), m.plan.seats[1].device.as_str()), ("net", "padA"));
    let v = m.view();
    assert!(v.host && v.ok_enabled && v.ok_text == "Open the lobby", "{:?}", m.trouble);
    assert_eq!(v.rows[1].who, "Your seat: Black");
    assert_eq!(v.name_states[0], -2, "only the host's row shows");
    m.nav("down");
    m.nav("down");
    assert_eq!(m.focus, Focus::Buttons);
    assert_eq!(m.nav("a"), Outcome::Accept);
    let plan = m.accepted.clone().unwrap();
    assert_eq!((plan.mode.as_str(), plan.seats[0].kind.as_str(), plan.seats[1].kind.as_str()), ("host", "net", "here"));
    let mut m2 = model(&mut src);
    m2.plan.seats[1].device = "padA".into();
    m2.plan.seats[1].kind = "here".into();
    assert_eq!(m2.pad_pressed("padA", "b", false), Outcome::Cancel);
}

#[test]
fn join_lists_found_games_and_picks_an_address() {
    let mut src = InjectedPads::new();
    let mut m = model(&mut src);
    m.set_mode_key("join");
    assert!(m.view().join && !m.ok_enabled(), "needs an address");
    let mut b = Browser::silent(Some("kramnikchess"));
    let now = Instant::now();
    let beacon = br#"{"game":"kramnikchess","name":"Dan","port":7778,"joined":1,"free":1,"title":"Kramnik chess","sgw":1,"release":"dev"}"#;
    let other = br#"{"game":"pokeriq","name":"Ann","port":7779}"#;
    assert!(b.parse(other, "192.168.1.9", now).is_none(), "another game is not listed");
    let g = b.parse(beacon, "::ffff:192.168.1.20", now).unwrap();
    assert_eq!(g.address, "192.168.1.20");
    assert!(b.insert(g));
    assert!(!b.insert(b.parse(beacon, "192.168.1.20", now + Duration::from_secs(1)).unwrap()), "unchanged: no change");
    m.set_found(b.games());
    let v = m.view();
    assert_eq!(v.found[..v.saved_from as usize], ["Kramnik chess · hosted by Dan · 1 seat free · 192.168.1.20:7778"]);
    m.pick_found(0);
    assert_eq!(m.plan.address, "192.168.1.20:7778");
    let shown = m.take_address_fill().expect("the Address box is filled");
    assert_eq!(shown, "192.168.1.20:7778");
    assert_eq!(m.take_address_fill(), None, "once: later typing is not overwritten");
    m.set_address(&shown);
    assert!(m.ok_enabled(), "{:?}", m.trouble);
    let plan = m.accept().unwrap();
    assert_eq!((plan.mode.as_str(), plan.address.as_str()), ("join", "192.168.1.20:7778"));
    assert!(b.expire(now + Duration::from_secs(10)), "a host gone quiet is forgotten");
    assert!(b.games().is_empty());
    m.set_address("host:notaport");
    assert!(m.accept().is_err());
}

#[test]
fn addresses_are_ranked_and_named() {
    let text = "1: lo    inet 127.0.0.1/8 scope host lo\n2: enp3s0    inet 192.168.1.20/24 brd 192.168.1.255 scope global enp3s0\n3: tailscale0    inet 100.64.0.7/32 scope global tailscale0\n4: docker0    inet 172.17.0.1/16 scope global docker0\n";
    let a = addresses_from(text);
    assert_eq!(a[0], ("100.64.0.7".to_string(), "Tailscale".to_string()));
    assert_eq!(a[1], ("192.168.1.20".to_string(), "local network".to_string()));
    assert_eq!(a[2].1, "other (docker0)");
}

#[test]
fn a_held_direction_repeats_after_the_delay() {
    let mut src = InjectedPads::new();
    let t0 = Instant::now();
    src.hold("p", "right", t0);
    let first = src.poll(t0);
    assert_eq!(first.len(), 1);
    assert!(!first[0].repeat);
    assert!(src.poll(t0 + Duration::from_millis(200)).is_empty());
    let r = src.poll(t0 + Duration::from_millis(360));
    assert!(r.len() == 1 && r[0].repeat);
    src.release("p", "right", t0 + Duration::from_millis(400));
    assert!(src.poll(t0 + Duration::from_millis(600)).is_empty());
    let mut t = PadTracker::new();
    let mut out = vec![];
    t.axis("p", "lx", 0.9, t0, &mut out);
    assert_eq!(out.len(), 1);
    assert_eq!(out[0].name, "right");
    t.axis("p", "lx", 0.4, t0, &mut out);
    assert!(t.is_held("p", "right"), "still held above the lower threshold");
    t.axis("p", "lx", 0.1, t0, &mut out);
    assert!(!t.is_held("p", "right"));
    let _ = FoundGame::line;
}

#[test]
fn monitors_are_named_with_their_size() {
    let mut src = InjectedPads::new();
    let m = model(&mut src).with_screen_labels(vec!["Monitor 1 (HDMI-1, 1920x1080)".into(), "Monitor 2 (DP-1, 1920x1080)".into()]);
    assert_eq!(m.view().rows[0].screen, "Monitor 1 (HDMI-1, 1920x1080)");
    let m2 = model(&mut src);
    assert_eq!(m2.view().rows[0].screen, "Monitor 1");
}

#[test]
fn devices_by_name_and_any_button_seats() {
    use iq_sgwplay::pads::{label, PadInfo};
    let p = |path: &str, name: &str| PadInfo { path: path.into(), name: name.into() };
    let list = vec![p("j", "Skyline Skyline Flight Stick"), p("x1", "Game Controller"), p("x2", "Game Controller")];
    assert_eq!(label(0, &list), "Skyline Flight Stick");
    assert_eq!(label(1, &list), "Game Controller (1)");
    assert_eq!(label(2, &list), "Game Controller (2)");
    assert_eq!(label(0, &[p("a", "Game Controller")]), "Game Controller");

    let mut src = InjectedPads::new();
    src.plug("stick", "Skyline Skyline Flight Stick");
    let mut m = model(&mut src);
    m.set_who(0, 0);
    assert!(m.view().hint.contains("Press a button on a game pad or joystick"), "{}", m.view().hint);
    let now = Instant::now();
    src.press("stick", "up");
    pump(&mut src, &mut m, now);
    assert!(!m.plan.seats.iter().any(|s| s.device == "stick"));
    src.press("stick", "button");
    pump(&mut src, &mut m, now);
    assert!(m.plan.seats.iter().any(|s| s.kind == "here" && s.device == "stick"), "the joystick has a seat");
    assert!(m.pad_seen.starts_with("Skyline Flight Stick pressed"), "{}", m.pad_seen);
}

#[test]
fn saved_monitors_are_clamped_and_a_new_player_gets_a_real_monitor() {
    own_home();
    let bridge = || Rules::new("bridgeiq", "bridgeIQ", &["North", "East", "South", "West"], 7777);
    let mut p = default_plan(&bridge());
    p.seats[0] = iq_sgwplay::seats::Seat::with(0, "ai", "", 0);
    p.seats[1] = iq_sgwplay::seats::Seat::with(1, "here", KEYBOARD, 0);
    p.seats[2] = iq_sgwplay::seats::Seat::with(2, "ai", "", 1);
    p.seats[1].name = "player 1".into();
    p.seats[2].name = "player 2".into();
    let mut m = LobbyModel::new(bridge(), Some(p.clone()), "po", vec![], 1);
    assert!(m.plan.seats.iter().all(|s| s.screen == 0), "saved monitors kept: {:?}", m.plan.seats);
    let ai = m.choices("local").iter().position(|c| c.kind == "ai").unwrap();
    let kb = m.choices("local").iter().position(|c| c.dev == KEYBOARD).unwrap();
    m.set_who(1, ai);
    m.set_who(2, kb);
    assert!(m.ok_enabled(), "Start stays grey: {:?}", m.trouble);
    assert_eq!(m.plan.seats[2].screen, 0);
    let mut m2 = LobbyModel::new(bridge(), Some(p.clone()), "po", vec![], 2);
    m2.set_who(2, kb);
    assert!(m2.trouble.iter().any(|t| t.contains("keyboard")), "two keyboards must be named: {:?}", m2.trouble);
    m2.set_who(1, ai);
    assert_eq!(m2.plan.seats[2].screen, 1, "South keeps its own monitor when one exists");
    assert!(m2.ok_enabled(), "{:?}", m2.trouble);
    m.plan.seats[2].screen = 3;
    m.set_name(2, "player 2");
    assert!(m.trouble.iter().any(|x| x == "South is set to Monitor 4, but this computer has 1 monitor."), "{:?}", m.trouble);
}

#[test]
fn join_lists_tailscale_hosts_beside_the_lan() {
    use iq_sgwplay::tailscale::Peer;
    let mut src = InjectedPads::new();
    let mut m = model(&mut src);
    m.set_mode_key("join");
    let mut b = Browser::silent(Some("kramnikchess"));
    let now = Instant::now();
    b.set_tailscale_hosts(vec![Peer { host: "laptop".into(), dns: "laptop.tail1234.ts.net".into(), addr: "100.101.102.103".into(), online: true }], 7778);
    assert!(b.poll(now), "a Tailscale host is new in the list");
    m.set_found(b.games());
    let v = m.view();
    assert_eq!(v.found[..v.saved_from as usize], ["Tailscale · hosted by laptop · 100.101.102.103:7778"]);
    m.pick_found(0);
    assert_eq!(m.plan.address, "100.101.102.103:7778");
    assert!(!b.poll(now + Duration::from_secs(9)));
    assert_eq!(b.games().len(), 1);
    b.set_tailscale_hosts(vec![], 7778);
    assert!(b.poll(now + Duration::from_secs(20)));
    assert!(b.games().is_empty());
}

#[test]
fn more_players_here_than_monitors_is_said_with_the_counts() {
    use iq_sgwplay::seats::{Plan, Seat};
    own_home();
    let mut src = InjectedPads::new();
    src.plug("gilrs:0", "Pad one");
    let r = Rules::new("pokeriq", "Poker", &["South", "West", "North"], 7779);
    let plan = Plan::new("pokeriq", "local", vec![Seat::with(0, "here", KEYBOARD, 0), Seat::with(1, "here", "gilrs:0", 0), Seat::with(2, "ai", "", 0)]);
    let m = LobbyModel::new(r, Some(plan), "Dan", src.pads(), 1);
    assert!(m.trouble.iter().any(|t| t == "2 players on this computer but 1 monitor: each player needs a monitor of their own."), "{:?}", m.trouble);
    assert!(!m.ok_enabled());
}

#[test]
fn each_player_here_chooses_a_sound_output() {
    use iq_sgwplay::seats::{Plan, Seat};
    use iq_sgwplay::sound::Sink;
    own_home();
    let mut src = InjectedPads::new();
    src.plug("gilrs:0", "Pad one");
    let r = Rules::new("pokeriq", "Poker", &["South", "West"], 7779);
    let plan = Plan::new("pokeriq", "local", vec![Seat::with(0, "here", KEYBOARD, 0), Seat::with(1, "ai", "", 0)]);
    let mut m = LobbyModel::new(r, Some(plan), "Dan", src.pads(), 2);
    assert_eq!(m.view().rows[0].sound, "", "no outputs listed: no choice shown");
    m.set_sinks(vec![
        Sink { name: "hdmi".into(), description: "Monitor speakers (HDMI)".into(), default: false },
        Sink { name: "usb".into(), description: "USB headset".into(), default: true },
    ]);
    assert_eq!(m.view().rows[0].sound, "Sound: this computer's default");
    assert_eq!(m.view().rows[1].sound, "", "a computer player has no output");
    m.step_sound(0, 1);
    m.step_sound(0, 1);
    assert_eq!(m.view().rows[0].sound, "Sound: USB headset");
    m.step_sound(0, 1);
    assert_eq!(m.plan.seats[0].sound, "", "round to the default again");
    m.step_sound(0, -1);
    let plan = m.accept().unwrap();
    assert_eq!(plan.seats[0].sound, "usb");
    let j = plan.seats[0].to_json();
    assert_eq!(j["sound"], "usb");
    assert!(plan.seats[1].to_json().get("sound").is_none());
    let env = iq_sgwplay::local::copy_env(&plan.seats[0], "127.0.0.1", 1, "t");
    assert!(env.contains(&("PIPEWIRE_NODE".into(), "usb".into())));
}

#[test]
fn two_sticks_need_no_keyboard_step() {
    own_home();
    let r = Rules { max_here: 2, ..Rules::new("racer", "Sim Racing", &["Car 1", "Car 2", "Car 3", "Car 4"], 47700) };
    let mut src = InjectedPads::new();
    src.plug("stickA", "Stick one");
    src.plug("stickB", "Stick two");
    let mut m = LobbyModel::new(r.clone(), Some(default_plan(&r)), "Dan", src.pads(), 2);
    assert_eq!(m.plan.seats[0].device, KEYBOARD);
    let now = Instant::now();
    src.press("stickA", "button");
    pump(&mut src, &mut m, now);
    src.press("stickB", "button");
    pump(&mut src, &mut m, now);
    let here: Vec<&str> = m.plan.here().iter().map(|s| s.device.as_str()).collect();
    assert_eq!(here.len(), 2, "{here:?}");
    assert!(here.contains(&"stickA") && here.contains(&"stickB") && !here.contains(&KEYBOARD), "{here:?}");
    let v = m.view();
    assert!(v.ok_enabled, "{}", v.trouble);
}

#[test]
fn go_seats_are_black_and_white_in_any_lobby() {
    own_home();
    let r = Rules { max_here: 2, layout: "either".into(), ..Rules::new("go", "Go", &["Black", "White"], 47830) };
    let plan = default_plan(&r);
    let v = LobbyModel::new(r, Some(plan), "Dan", vec![], 2).view();
    assert_eq!((v.rows[0].colour, v.rows[1].colour), ((0x33, 0x33, 0x33), (0xf2, 0xf2, 0xf2)));
}

#[test]
fn sim_racing_keeps_one_device_per_car() {
    own_home();
    let r = Rules { max_here: 2, one_device_per_seat: true, ..Rules::new("racer", "Sim Racing", &["Car 1", "Car 2", "Car 3", "Car 4"], 47700) };
    let mut src = InjectedPads::new();
    src.plug("stickA", "Stick one");
    let mut plan = default_plan(&r);
    plan.mode = "host".into();
    plan.seats[1].kind = "here".into();
    plan.seats[1].device = KEYBOARD.into();
    plan.seats[2].kind = "net".into();
    let mut m = LobbyModel::new(r.clone(), Some(plan), "Dan", src.pads(), 2);
    assert_eq!((m.plan.seats[1].kind.as_str(), m.plan.seats[0].device.as_str()), ("net", KEYBOARD), "{:?}", m.plan.seats);
    assert!(m.view().ok_enabled, "{}", m.view().trouble);
    let stick = |m: &LobbyModel| m.choices("host").iter().position(|c| c.dev == "stickA").unwrap();
    m.set_who(1, stick(&m));
    m.set_who(0, stick(&m));
    assert_eq!((m.plan.seats[0].device.as_str(), m.plan.seats[1].device.as_str()), ("stickA", KEYBOARD));
    assert!(m.view().ok_enabled, "{}", m.view().trouble);
    let kb = m.choices("host").iter().position(|c| c.dev == KEYBOARD).unwrap();
    m.set_who(2, kb);
    assert_eq!((m.plan.seats[1].kind.as_str(), m.plan.seats[2].device.as_str()), ("net", KEYBOARD));
    assert!(m.view().ok_enabled, "{}", m.view().trouble);
    let mut plain = LobbyModel::new(Rules { one_device_per_seat: false, ..r }, Some(default_plan(&Rules::new("racer", "Sim Racing", &["Car 1", "Car 2", "Car 3", "Car 4"], 47700))), "Dan", src.pads(), 2);
    let kb = plain.choices("local").iter().position(|c| c.dev == KEYBOARD).unwrap();
    plain.set_who(1, kb);
    assert!(!plain.view().ok_enabled);
}

#[test]
fn poker_host_keeps_one_keyboard() {
    own_home();
    let names: Vec<String> = (1..=6).map(|i| format!("Seat {i}")).collect();
    let refs: Vec<&str> = names.iter().map(|s| s.as_str()).collect();
    let r = Rules { max_here: 4, layout: "either".into(), one_device_per_seat: true, ..Rules::new("pokeriq", "Poker", &refs, 7778) };
    let mut src = InjectedPads::new();
    let mut plan = default_plan(&r);
    plan.seats[1].kind = "here".into();
    plan.seats[1].device = KEYBOARD.into();
    plan.seats[1].screen = 1;
    let mut m = LobbyModel::new(r.clone(), Some(plan), "Ann", src.pads(), 2);
    assert_eq!(m.plan.seats[1].kind, "ai", "{:?}", m.plan.seats);
    let kb = m.choices("local").iter().position(|c| c.dev == KEYBOARD).unwrap();
    m.set_who(1, kb);
    assert_eq!(m.plan.seats.iter().filter(|s| s.device == KEYBOARD).count(), 1, "{:?}", m.plan.seats);
    m.plan.seats[0].kind = "here".into();
    m.plan.seats[0].device = KEYBOARD.into();
    let host = iq_sgwplay::lobby::MODES.iter().position(|(k, _)| *k == "host").unwrap();
    m.set_mode(host);
    let v = m.view();
    assert_eq!(m.plan.seats.iter().filter(|s| s.kind == "here" && s.device == KEYBOARD).count(), 1, "{:?}", m.plan.seats);
    assert!(m.plan.seats.iter().any(|s| s.kind == "net"), "a seat is open for a network player: {:?}", m.plan.seats);
    assert!(v.ok_enabled && v.trouble.is_empty(), "{}", v.trouble);
}

#[test]
fn every_player_here_names_themselves() {
    own_home();
    let r = iq_sgwplay::seats::require_names(Rules { max_here: 2, layout: "either".into(), one_device_per_seat: true, ..Rules::new("go", "Go", &["Black", "White"], 47812) });
    let mut src = InjectedPads::new();
    src.plug("padA", "Pad one");
    let mut plan = default_plan(&r);
    plan.seats[1].kind = "here".into();
    plan.seats[1].device = "padA".into();
    plan.seats[1].screen = 1;
    let mut m = LobbyModel::new(r.clone(), Some(plan), "Dan", src.pads(), 2);
    assert!(m.plan.name.is_empty(), "no name from the account: {:?}", m.plan.name);
    assert!(!m.view().ok_enabled);
    assert!(m.view().trouble.contains("Type a name in each highlighted box: Black, White"), "{}", m.view().trouble);
    m.set_name(0, "Ann");
    assert!(!m.view().ok_enabled, "White has no name yet");
    assert!(m.view().trouble.contains("highlighted box: White "), "{}", m.view().trouble);
    m.set_name(1, " ann ");
    assert!(!m.view().ok_enabled);
    assert!(m.view().trouble.contains("both called \"Ann\""), "{}", m.view().trouble);
    assert!(m.accept().is_err());
    m.set_name(1, "Bo");
    assert!(m.view().trouble.contains("round swatches next to the name: Black, White."), "{}", m.view().trouble);
    m.set_colour(0, 0);
    m.set_colour(1, 0);
    assert_eq!(m.plan.seats[1].colour, "", "a colour another player has is not taken");
    assert_eq!(m.view().rows[1].pcolours, "t......", "and is shown taken");
    m.set_colour(1, 1);
    assert!(m.view().ok_enabled, "{}", m.view().trouble);
    let p = m.accept().unwrap();
    assert_eq!((p.seats[0].colour.as_str(), p.seats[1].colour.as_str()), ("orange", "sky"));
    assert_eq!((p.seats[0].name.as_str(), p.seats[1].name.as_str()), ("Ann", "Bo"));
    m.set_name(1, "");
    assert!(!m.view().ok_enabled);
    m.set_mode_key("join");
    m.set_address("127.0.0.1");
    assert!(m.view().trouble.contains("You"), "{}", m.view().trouble);
    m.set_join_name("Cy");
    m.set_join_colour(2);
    assert!(m.view().ok_enabled, "{}", m.view().trouble);
    assert_eq!(m.plan.colour, "orange");
    m.set_taken_elsewhere(vec!["orange".into()]);
    assert_eq!(m.plan.colour, "sky");
    assert_eq!(m.view().join_pcolours, "-a-----", "the colour given is shown, no choice");
    assert!(m.view().ok_enabled && !m.view().trouble.contains("taken"), "{}", m.view().trouble);
    m.set_taken_elsewhere(vec![]);
    m.set_join_name("");
    assert!(!m.view().ok_enabled, "a cleared name is no name");
    let r4 = iq_sgwplay::seats::require_names(Rules { max_here: 2, ..Rules::new("racer", "Sim Racing", &["Car 1", "Car 2", "Car 3", "Car 4"], 47700) });
    let mut j = LobbyModel::new(r4.clone(), Some(default_plan(&r4)), "", src.pads(), 2);
    j.set_mode_key("join");
    j.set_address("127.0.0.1");
    j.set_join_name("Cy");
    j.set_extra(0, 1);
    assert_eq!(j.view().extras[0].pcolours, "-a-----");
    assert!(j.view().trouble.contains("More player 1"), "{}", j.view().trouble);
    j.set_extra_name(0, "cy");
    assert!(j.view().trouble.contains("both called"), "{}", j.view().trouble);
    j.set_extra_name(0, "Di");
    assert!(j.view().ok_enabled, "{}", j.view().trouble);
    assert_eq!(j.accept().unwrap().extra[0].name, "Di");
    let plain = LobbyModel::new(Rules::new("go", "Go", &["Black", "White"], 47812), Some(default_plan(&Rules::new("go", "Go", &["Black", "White"], 47812))), "Dan", src.pads(), 1);
    assert_eq!(plain.plan.name, "Dan");
    assert!(plain.view().ok_enabled, "{}", plain.view().trouble);
}

#[test]
fn window_label_names_the_player() {
    use iq_sgwplay::seats::window_label;
    assert_eq!(window_label("Ann", "Black"), "Ann: Black");
    assert_eq!(window_label(" ", "Black"), "Black");
    assert_eq!(window_label("Ann", ""), "Ann");
}

#[test]
fn a_found_game_carries_the_hosts_colours() {
    let b = Browser::silent(Some("go"));
    let msg = iq_sgwplay::beacon::message("go", "Ann", 47812, Some(&|| { let mut m = serde_json::Map::new(); m.insert("colours".into(), serde_json::json!(["violet", "red"])); m }));
    let g = b.parse(&msg, "192.168.1.20", Instant::now()).unwrap();
    assert_eq!(g.colours, vec!["violet".to_string(), "red".to_string()]);
    assert_eq!(iq_sgwplay::seats::free_colour(&g.colours), Some("orange"));
}

#[test]
fn a_guest_gives_way_to_the_hosts_colour() {
    use iq_sgwplay::seats::own_or_free_colour;
    assert_eq!(own_or_free_colour("violet", &["sky".into()]), "violet");
    assert_eq!(own_or_free_colour("sky", &["sky".into()]), "orange");
    assert_eq!(own_or_free_colour("", &["orange".into()]), "sky");
    assert_eq!(own_or_free_colour("nonsense", &[]), "orange");
}

#[test]
fn a_saved_green_becomes_violet_and_white_magenta() {
    use iq_sgwplay::seats::{PLAYER_COLOURS, Plan, colour_rgb, colour_words, current_colour, free_colour, own_or_free_colour};
    for gone in ["green", "white"] {
        assert!(PLAYER_COLOURS.iter().all(|c| c.0 != gone && !c.1.to_lowercase().contains(gone)), "{gone} is not offered");
    }
    let keys: Vec<&str> = PLAYER_COLOURS.iter().map(|c| c.0).collect();
    assert_eq!(keys, ["orange", "sky", "yellow", "violet", "magenta", "pink", "red"]);
    assert_eq!((current_colour("green"), current_colour("white"), current_colour("sky")), ("violet", "magenta", "sky"));
    assert_eq!(colour_rgb("green"), colour_rgb("violet"));
    assert_eq!(colour_rgb("white"), colour_rgb("magenta"));
    assert_eq!((colour_words("green"), colour_words("white")), ("Violet", "Magenta"));
    assert!(PLAYER_COLOURS.iter().all(|c| c.2 .0.min(c.2 .1).min(c.2 .2) < 140), "a colour near white");
    let p = Plan::from_json(r#"{"game":"go","mode":"join","name":"Ann","colour":"green","seats":[{"index":0,"kind":"here","name":"Ann","colour":"green"}],"extra":[{"index":-1,"kind":"here","name":"Bo","colour":"green"}]}"#).unwrap();
    assert_eq!((p.colour.as_str(), p.seats[0].colour.as_str(), p.extra[0].colour.as_str()), ("violet", "violet", "violet"));
    assert_eq!(own_or_free_colour("green", &["sky".into()]), "violet");
    assert_eq!(own_or_free_colour("violet", &["green".into()]), "orange");
    assert_eq!(free_colour(&["orange".into(), "sky".into(), "green".into()]), Some("yellow"));
    let p = Plan::from_json(r#"{"game":"poker","mode":"local","seats":[{"index":0,"kind":"here","name":"Di","colour":"white"}]}"#).unwrap();
    assert_eq!(p.seats[0].colour, "magenta");
    assert_eq!(own_or_free_colour("white", &[]), "magenta");
}

#[test]
fn the_slint_swatches_are_the_player_colours() {
    let hex: Vec<String> = iq_sgwplay::seats::PLAYER_COLOURS.iter().map(|c| format!("#{:02x}{:02x}{:02x}", c.2 .0, c.2 .1, c.2 .2)).collect();
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
    for f in ["iq_ui/ui/lobby.slint", "games/racer_launcher/ui/main.slint"] {
        let text = std::fs::read_to_string(root.join(f)).unwrap();
        assert!(text.contains(&format!("[{}]", hex.join(", "))), "{f}: the palette is not {hex:?}");
        assert!(!text.contains("\"Green\""), "{f}");
    }
}

#[test]
fn the_box_to_fill_is_marked_and_start_says_why() {
    use iq_sgwplay::lobby::{COLOUR_NONE, NAME_BLANK, NAME_BOX, NAME_FIRST};
    own_home();
    let r = iq_sgwplay::seats::require_names(Rules { max_here: 2, ..Rules::new("racer", "Sim Racing", &["Car 1", "Car 2", "Car 3", "Car 4"], 47700) });
    let mut src = InjectedPads::new();
    src.plug("padA", "Pad one");
    let mut m = LobbyModel::new(r.clone(), Some(default_plan(&r)), "", src.pads(), 2);
    let v = m.view();
    assert_eq!(v.name_states, [NAME_BOX | NAME_BLANK | NAME_FIRST | COLOUR_NONE, -1, -1, -1], "Car 1's box is the one to fill; the computer's rows have none");
    assert!(v.trouble.contains("Type a name in the highlighted box: Car 1"), "{}", v.trouble);
    assert_eq!(v.ok_why, "Start needs a name and a colour for Car 1.");
    m.pad_pressed("padA", "a", false);
    assert_eq!(m.view().name_states[1], NAME_BOX | NAME_BLANK | COLOUR_NONE);
    m.set_name(0, "Ann");
    m.set_colour(0, 0);
    let v = m.view();
    assert_eq!(v.name_states[0], NAME_BOX);
    assert_eq!(v.name_states[1], NAME_BOX | NAME_BLANK | NAME_FIRST | COLOUR_NONE, "now Car 2's box is the one to fill");
    assert_eq!(v.ok_why, "Start needs a name and a colour for Car 2.");
    m.pad_pressed("padA", "y", false);
    assert!(m.typing());
    let b = m.view().board;
    assert!(b.open && b.title == "Name for Car 2" && b.sel == 0, "{b:?}");
    assert_eq!(b.labels.len(), iq_pad::letters::N_KEYS);
    assert_eq!(b.labels[0], "A");
    m.pad_pressed("padA", "a", false);
    m.pad_pressed("padA", "down", false);
    for _ in 0..3 {
        m.pad_pressed("padA", "right", false);
    }
    assert_eq!(m.view().board.labels[13], "n", "after the first letter the keys are small letters");
    m.pad_pressed("padA", "a", false);
    assert_eq!(m.view().name_typing[1], "An_", "the row shows the name being typed");
    assert_eq!(m.view().board.text, "An_");
    assert_eq!(m.plan.seats[1].name, "An", "the name fills in as it is typed");
    m.pad_pressed("padA", "start", false);
    assert!(!m.typing() && !m.view().board.open);
    assert_eq!(m.plan.seats[1].name, "An");
    m.pad_pressed("padA", "x", false);
    let v = m.view();
    assert!(v.ok_enabled, "{}", v.trouble);
    assert_eq!(v.ok_why, "");
    m.pad_pressed("padA", "y", false);
    m.pad_pressed("padA", "b", false);
    assert_eq!(m.plan.seats[1].name, "A");
    m.pad_pressed("padA", "b", false);
    m.pad_pressed("padA", "b", false);
    assert!(!m.typing());
    assert_eq!(m.plan.seats[1].name, "An");
    m.pad_pressed("padA", "y", false);
    m.board_click(iq_pad::letters::CHARS.iter().position(|c| *c == 'E').unwrap());
    m.board_click(iq_pad::letters::OK);
    assert!(!m.typing());
    assert_eq!(m.plan.seats[1].name, "Ane");
}

#[test]
fn single_player_asks_for_a_name_and_a_colour() {
    own_home();
    let _ = std::fs::remove_file(iq_sgwplay::seats::plan_path("racer_solo"));
    let r = iq_sgwplay::seats::require_names(Rules { max_here: 2, ..Rules::new("racer_solo", "Sim Racing", &["Car 1", "Car 2", "Car 3", "Car 4"], 47700) });
    let mut src = InjectedPads::new();
    src.plug("padA", "Pad one");
    let mut m = LobbyModel::new(r.clone(), Some(default_plan(&r)), "", src.pads(), 2).into_solo();
    m.set_name(0, "");
    let v = m.view();
    assert!(v.solo && v.modes.is_empty(), "no ways to play: {:?}", v.modes);
    assert_eq!(v.title, "Sim Racing: single player");
    assert_eq!(v.name_states[1..], [-2, -2, -2], "the computer's rows are not shown");
    assert!(!v.ok_enabled);
    assert_eq!(m.stops(), [Focus::Who(0), Focus::Buttons]);
    m.pad_pressed("padA", "a", false);
    assert_eq!(m.plan.here().len(), 1);
    assert_eq!(m.plan.seats[0].device, "padA");
    m.set_mode_key("host");
    assert_eq!(m.mode_key(), "local", "single player cannot become hosting");
    m.set_name(0, "Ann");
    m.set_colour(0, 1);
    assert_eq!(m.pad_pressed("padA", "start", false), Outcome::Accept);
    assert_eq!(m.accepted.as_ref().unwrap().seats[0].colour, "sky");
    assert!(!iq_sgwplay::seats::plan_path("racer_solo").exists(), "single player saves no plan");
}

#[test]
fn joining_a_pad_types_your_name_on_the_letter_board() {
    own_home();
    let r = iq_sgwplay::seats::require_names(Rules { max_here: 2, ..Rules::new("racer", "Sim Racing", &["Car 1", "Car 2", "Car 3", "Car 4"], 47700) });
    let mut src = InjectedPads::new();
    src.plug("padA", "Pad one");
    let mut m = LobbyModel::new(r.clone(), Some(default_plan(&r)), "", src.pads(), 2);
    m.set_mode_key("join");
    assert_eq!(m.mode_key(), "join");
    m.set_join_name("");
    m.pad_pressed("padA", "a", false);
    m.pad_pressed("padA", "y", false);
    let b = m.view().board;
    assert!(b.open && b.title == "Name for you", "{b:?}");
    for k in ["a", "right", "a"] {
        m.pad_pressed("padA", k, false);
    }
    assert_eq!(m.view().join_name, "Ab");
    m.pad_pressed("padA", "y", false);
    assert!(!m.typing());
    assert_eq!(m.plan.name, "Ab");
}

#[test]
fn join_refuses_a_found_game_of_another_release() {
    let mut src = InjectedPads::new();
    let mut m = model(&mut src);
    m.set_mode_key("join");
    let b = Browser::silent(Some("kramnikchess"));
    let now = Instant::now();
    let other = br#"{"game":"kramnikchess","name":"Dan","port":7778,"free":1,"title":"Kramnik chess","release":"261214-1530"}"#;
    let older = br#"{"game":"kramnikchess","name":"Eve","port":7779,"free":1,"title":"Kramnik chess"}"#;
    let here = br#"{"game":"kramnikchess","name":"Fay","port":7780,"free":1,"title":"Kramnik chess","release":"261214-1530"}"#;
    let games = vec![b.parse(other, "192.0.2.20", now).unwrap(), b.parse(older, "192.0.2.21", now).unwrap(), b.parse(here, "127.0.0.1", now).unwrap()];
    m.set_found(games);
    let v = m.view();
    assert_eq!(v.found[0], "Kramnik chess · hosted by Dan · 1 seat free · another release: 261214-1530 · 192.0.2.20:7778");
    assert_eq!(v.found[1], "Kramnik chess · hosted by Eve · 1 seat free · another release · 192.0.2.21:7779");
    assert!(!v.found[2].contains("another release"), "this computer: not checked");
    m.pick_found(0);
    assert!(!m.ok_enabled());
    let t = m.trouble.iter().find(|t| t.contains("All players need the same release")).expect("the release in the trouble list");
    assert!(t.contains("developer build") && t.contains("261214-1530"), "{t}");
    m.pick_found(1);
    assert!(m.trouble.iter().any(|t| t.contains("no release")), "{:?}", m.trouble);
    m.pick_found(2);
    assert!(!m.trouble.iter().any(|t| t.contains("release")), "{:?}", m.trouble);
}

#[test]
fn hosting_is_the_hosts_seat_and_how_many_others() {
    own_home();
    let r = Rules::new("poker", "Poker", &["Seat 1", "Seat 2", "Seat 3", "Seat 4", "Seat 5", "Seat 6"], 47820);
    let mut m = LobbyModel::new(r, Some(default_plan(&Rules::new("poker", "Poker", &["Seat 1", "Seat 2", "Seat 3", "Seat 4", "Seat 5", "Seat 6"], 47820))), "Dan", vec![], 1);
    m.set_mode_key("host");
    assert_eq!((m.host_seat(), m.others(), m.max_others()), (0, 1, 5));
    assert_eq!(m.layout_text(), "Other players who may join: 1 (at most 5; the computer plays the rest)");
    m.step_layout(1);
    m.step_layout(1);
    assert_eq!(m.others(), 3);
    for _ in 0..9 {
        m.step_layout(1);
    }
    assert_eq!(m.others(), 5, "at most every other seat");
    m.set_others(2);
    m.set_host_seat(4);
    assert_eq!(m.host_seat(), 4);
    let kinds: Vec<&str> = m.plan.seats.iter().map(|s| s.kind.as_str()).collect();
    assert_eq!(kinds, ["net", "ai", "ai", "ai", "here", "net"], "the open seats follow the host's");
    assert_eq!(m.plan.seats.iter().filter(|s| s.kind == "net").count(), 2);
    assert_eq!(m.plan.seats.iter().filter(|s| s.kind == "here").count(), 1);
    m.set_host_password("fish");
    let v = m.view();
    assert_eq!(v.name_states.iter().filter(|s| **s == -2).count(), 5, "only the host's row");
    let mut src = InjectedPads::new();
    src.plug("padA", "Pad one");
    m.set_pads(src.pads());
    m.pad_pressed("padA", "a", false);
    assert_eq!(m.plan.seats[4].device, "padA");
    assert_eq!(m.plan.seats.iter().filter(|s| s.kind == "here").count(), 1);
    m.set_mode_key("local");
    m.set_mode_key("host");
    assert_eq!(m.plan.seats.iter().filter(|s| s.kind == "here").count(), 1);
}

#[test]
fn join_is_first_and_the_default_without_a_saved_plan() {
    own_home();
    let keys: Vec<&str> = iq_sgwplay::lobby::MODES.iter().map(|m| m.0).collect();
    assert_eq!(keys, ["join", "host"]);
    let r = Rules::new("lobbyorder", "Order", &["Seat 1", "Seat 2"], 47999);
    let _ = std::fs::remove_file(iq_sgwplay::seats::plan_path(&r.game));
    let m = LobbyModel::new(r.clone(), None, "Dan", vec![], 1);
    assert_eq!((m.mode_key(), m.view().mode), ("join", 0), "no saved plan: Join");
    assert_eq!(m.view().modes, ["Join", "Host"]);
    let mut p = default_plan(&r);
    p.mode = "local".into();
    iq_sgwplay::seats::save(&p);
    assert_eq!(LobbyModel::new(r.clone(), None, "Dan", vec![], 1).mode_key(), "host");
    let mut p = default_plan(&r);
    p.mode = "host".into();
    iq_sgwplay::seats::save(&p);
    assert_eq!(LobbyModel::new(r.clone(), None, "Dan", vec![], 1).mode_key(), "host");
    let _ = std::fs::remove_file(iq_sgwplay::seats::plan_path(&r.game));
}

#[test]
fn a_typed_address_is_saved_and_listed_next_time() {
    own_home();
    let r = iq_sgwplay::seats::require_names(Rules::new("savedaddr", "Saved", &["Seat 1", "Seat 2"], 47998));
    let mut m = LobbyModel::new(r.clone(), Some(default_plan(&r)), "", vec![], 1);
    m.set_mode_key("join");
    m.set_join_name("Bo");
    m.set_join_colour(1);
    m.set_address("far-desk-1216");
    assert!(m.accept().is_ok(), "{}", m.view().trouble);
    assert!(iq_sgwplay::hosts::load().iter().any(|a| a == "far-desk-1216"), "{:?}", iq_sgwplay::hosts::load());
    let mut n = LobbyModel::new(r.clone(), Some(default_plan(&r)), "", vec![], 1);
    n.set_mode_key("join");
    n.set_found(vec![FoundGame { address: "192.168.1.9".into(), port: 47998, game: "savedaddr".into(), title: "Saved".into(), name: "Ann".into(), joined: None, free: None, seen: Instant::now(), colours: vec![], release: None, locked: false }]);
    let v = n.view();
    assert_eq!(v.saved_from, 1);
    let at = v.found.iter().position(|l| l.starts_with("far-desk-1216")).expect("the saved address is listed");
    assert!(at >= 1 && v.found[at].contains("typed before"), "{:?}", v.found);
    n.pick_found(at);
    assert_eq!(n.take_address_fill().as_deref(), Some("far-desk-1216"));
    assert_eq!(n.plan.address, "far-desk-1216");
    assert!(n.stops().contains(&Focus::Found(at)));
    n.pick_found(0);
    n.set_join_name("Bo");
    n.set_join_colour(1);
    assert!(n.accept().is_ok());
    assert!(!iq_sgwplay::hosts::load().iter().any(|a| a.starts_with("192.168.1.9")));
    let at = n.view().found.iter().position(|l| l.starts_with("far-desk-1216")).unwrap();
    n.forget_saved(at);
    assert!(!iq_sgwplay::hosts::load().iter().any(|a| a == "far-desk-1216"));
}

#[test]
fn hosting_tells_the_local_network_and_tailscale_addresses() {
    own_home();
    let r = Rules::new("telltest", "Tell", &["Seat 1", "Seat 2", "Seat 3"], 47997);
    let mut m = LobbyModel::new(r.clone(), Some(default_plan(&r)), "Ann", vec![], 1);
    m.set_mode_key("host");
    m.addresses = vec![("192.168.1.20".into(), "local network".into())];
    m.tailscale = None;
    let v = m.view();
    assert_eq!(v.tell, iq_sgwplay::lobby::OPEN_FIRST);
    assert!(!v.tell.contains("192.168"), "{}", v.tell);
    assert_eq!(m.tell_lines().join("\n"), "On this local network: it is in their Join list (or they type 192.168.1.20)\nTailscale is not running on this computer (needed only for players outside this local network)");
    m.tailscale = Some(iq_sgwplay::tailscale::SelfInfo { host: "my-desk".into(), dns: "my-desk.tail1234.ts.net".into(), addr: "100.101.102.103".into() });
    m.addresses.push(("100.101.102.103".into(), "Tailscale".into()));
    m.set_port("47001");
    let v = m.view();
    let t = m.tell_lines().join("\n");
    assert!(t.ends_with("From further away, over Tailscale: they type my-desk:47001 (or 100.101.102.103:47001)"), "{t}");
    assert!(t.contains("they type 192.168.1.20:47001)"), "{t}");
    assert_eq!(v.tell, iq_sgwplay::lobby::OPEN_FIRST);
    assert!(v.addresses.contains("Over Tailscale: 100.101.102.103:47001 (my-desk)"), "{}", v.addresses);
    assert_eq!(v.ok_text, "Open the lobby");
    m.set_mode_key("join");
    assert_eq!(m.view().tell, "");
}

#[test]
fn the_first_screens_never_offer_more_players_here() {
    own_home();
    let r = iq_sgwplay::seats::require_names(Rules { max_here: 2, ..Rules::new("racer", "Sim Racing", &["Car 1", "Car 2", "Car 3", "Car 4"], 47700) });
    let mut src = InjectedPads::new();
    src.plug("padA", "Pad one");
    src.plug("padB", "Pad two");
    let mut m = LobbyModel::new(r.clone(), None, "", src.pads(), 2);
    assert_eq!(m.mode_key(), "join");
    m.pad_pressed("padB", "a", false);
    m.controller_pressed("padA", "a", false);
    let v = m.view();
    assert!(v.extras.iter().all(|e| !e.pad), "no more-player row: {:?}", v.extras);
    assert!(v.extra_name_states.iter().all(|s| *s == -2), "every more-player row hidden: {:?}", v.extra_name_states);
    let words = format!("{} {} {} {:?}", v.hint, v.mode_words, v.head, v.modes);
    for w in ["another player", "this PC", "on this computer", "More player"] {
        assert!(!words.contains(w), "{w:?} in the join screen: {words}");
    }
    m.set_mode_key("host");
    m.pad_pressed("padA", "a", false);
    let v = m.view();
    assert_eq!(v.rows.iter().filter(|r| !r.who.is_empty() && v.name_states[v.rows.iter().position(|x| x == *r).unwrap()] != -2).count(), 1, "hosting: the host's own row only");
    let words = format!("{} {} {} {}", v.hint, v.mode_words, v.layout_text, v.tell);
    for w in ["another player", "this PC", "More player"] {
        assert!(!words.contains(w), "{w:?} in the host screen: {words}");
    }
    assert_eq!(m.plan.seats.iter().filter(|s| s.kind == "here").count(), 1);
}

#[test]
fn a_player_added_here_takes_an_open_seat_or_joins_this_computers_players() {
    let r = Rules::new("racer", "Sim Racing", &["Car 1", "Car 2", "Car 3"], 47700);
    let mut host = default_plan(&r);
    host.mode = "host".into();
    host.seats[1].kind = "net".into();
    host.seats[2].kind = "ai".into();
    assert_eq!(host.add_local("pad-bo", 1, "Bo", "sky"), Some(1));
    assert_eq!((host.seats[1].kind.as_str(), host.seats[1].device.as_str(), host.seats[1].screen, host.seats[1].name.as_str()), ("here", "pad-bo", 1, "Bo"));
    assert_eq!(host.add_local("pad-cy", 0, "Cy", ""), None, "no open seat left: the computer's seat is not taken");
    let mut join = default_plan(&r);
    join.mode = "join".into();
    assert_eq!(join.add_local("pad-ed", 1, "Ed", "violet"), Some(-1));
    assert_eq!((join.extra[0].device.as_str(), join.extra[0].name.as_str()), ("pad-ed", "Ed"));
    assert_eq!(iq_sgwplay::seats::players_here(&join, &r).len(), 2, "this computer's two players");
}
