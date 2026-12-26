// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use std::cell::RefCell;
use std::io;
use std::path::PathBuf;
use std::rc::Rc;

use i_slint_backend_testing::ElementHandle;
use iq_pad::kind::{DeviceDesc, parse_bitmap};
use iq_sgwplay::pads::SharedPads;
use iq_sgwplay::seats::Plan;
use sgw::week::{Child, Ctl, LaunchCmd, Menu, Spawner, Week, build_menu_with};
use slint::{ComponentHandle, Model};

struct FakeChild;

impl Child for FakeChild {
    fn running(&mut self) -> bool {
        false
    }
}

#[derive(Clone, Default)]
struct Fake {
    log: Rc<RefCell<Vec<LaunchCmd>>>,
}

impl Spawner for Fake {
    fn spawn(&self, cmd: &LaunchCmd) -> io::Result<Box<dyn Child>> {
        self.log.borrow_mut().push(cmd.clone());
        Ok(Box::new(FakeChild))
    }
}

fn click(menu: &Menu, label: &str) {
    let b = ElementHandle::find_by_accessible_label(menu, label).next().unwrap_or_else(|| panic!("no button {label}"));
    let (p, s) = (b.absolute_position(), b.size());
    use slint::platform::{PointerEventButton, WindowEvent};
    let pos = slint::LogicalPosition::new(p.x + s.width / 2.0, p.y + s.height / 2.0);
    let w = menu.window();
    w.dispatch_event(WindowEvent::PointerMoved { position: pos });
    w.dispatch_event(WindowEvent::PointerPressed { position: pos, button: PointerEventButton::Left });
    w.dispatch_event(WindowEvent::PointerReleased { position: pos, button: PointerEventButton::Left });
}

struct Bed {
    fake: Fake,
    pads: SharedPads,
    menu: Menu,
    ctl: Ctl,
    _t: slint::Timer,
}

fn bed(home: &PathBuf) -> Bed {
    std::fs::create_dir_all(home).unwrap();
    unsafe { iq_common::test_support::isolate_home(home) };
    unsafe { std::env::set_var("XDG_CONFIG_HOME", home.join(".config")) };
    let fake = Fake::default();
    let pads = SharedPads::new();
    let root = home.join("suite");
    let day = root.join("bin/sgw-day");
    std::fs::create_dir_all(day.parent().unwrap()).unwrap();
    std::fs::write(&day, "#!/bin/sh\n").unwrap();
    use std::os::unix::fs::PermissionsExt;
    std::fs::set_permissions(&day, std::fs::Permissions::from_mode(0o755)).unwrap();
    let week = Week::new(Box::new(fake.clone()), PathBuf::from("/fake/path/sgw"), Some(root));
    let (menu, t, ctl) = build_menu_with(week, Box::new(pads.clone()), false);
    menu.show().unwrap();
    Bed { fake, pads, menu, ctl, _t: t }
}

const XBOX: &str = "gilrs:0";
const STICK: &str = "gilrs:1";
const WHEEL: &str = "gilrs:2";
const STICK_NODE: &str = "evdev:/dev/input/by-id/usb-Logitech_Logitech_Extreme_3D-event-joystick";
const XBOX_NODE: &str = "evdev:/dev/input/by-id/usb-Microsoft_Controller-event-joystick";

fn xbox360() -> DeviceDesc {
    DeviceDesc { name: "Microsoft X-Box 360 pad".into(), vendor: Some(0x045e), product: Some(0x028e), axes: parse_bitmap("3003f", 64), buttons: parse_bitmap("7cdb000000000000 0 0 0 0", 64), sdl_mapping: true }
}

fn extreme_3d() -> DeviceDesc {
    DeviceDesc { name: "Logitech Logitech Extreme 3D".into(), vendor: Some(0x046d), product: Some(0xc215), axes: vec![0, 1, 5, 6, 16, 17], buttons: (0x120..0x12c).collect(), sdl_mapping: false }
}

fn wheel() -> DeviceDesc {
    DeviceDesc { name: "Logitech G29 Driving Force Racing Wheel".into(), vendor: Some(0x046d), product: Some(0xc24f), axes: vec![0, 1, 2, 5, 16, 17], buttons: (0x120..0x12f).collect(), sdl_mapping: false }
}

#[derive(Clone, Copy, Debug)]
enum Set {
    Keyboard,
    Pad,
    PadStick,
    Wheel,
}

fn plug(b: &Bed, set: Set) {
    if matches!(set, Set::Pad | Set::PadStick) {
        b.pads.plug_desc(XBOX, xbox360());
        b.pads.set_node(XBOX, XBOX_NODE);
    }
    if matches!(set, Set::PadStick) {
        b.pads.plug_desc(STICK, extreme_3d());
        b.pads.set_node(STICK, STICK_NODE);
    }
    if matches!(set, Set::Wheel) {
        b.pads.plug_desc(WHEEL, wheel());
    }
    b.ctl.pump();
}

fn plan_of(cmd: &LaunchCmd) -> Plan {
    let json = &cmd.env.iter().find(|(k, _)| k == "SGW_PLAN").expect("SGW_PLAN").1;
    Plan::from_json(json).expect("a plan")
}

fn who(menu: &Menu, r: usize) -> String {
    menu.get_lobby().rows.row_data(r).map(|x| x.who.to_string()).unwrap_or_default()
}

fn offered(b: &Bed, r: i32) -> Vec<String> {
    let mut seen = vec![who(&b.menu, r as usize)];
    for _ in 0..8 {
        b.menu.invoke_lobby_who(r, 1);
        let w = who(&b.menu, r as usize);
        if seen.contains(&w) {
            break;
        }
        seen.push(w);
    }
    seen
}

const DAYS: [(&str, usize); 6] = [("Monday Poker", 0), ("Tuesday Ultimate", 1), ("Wednesday Kramnik Chess", 2), ("Thursday Go", 3), ("Friday Bridge", 4), ("Saturday Sim Racing", 5)];

#[test]
fn every_single_player_form_has_its_seat_and_sticks_only_where_the_game_drives_with_them() {
    i_slint_backend_testing::init_no_event_loop();
    unsafe { std::env::set_var("SGW_TODAY", "WED") };
    unsafe { std::env::set_var("SGW_SCREENS", "1") };
    let base = match std::env::var("SGW_TEST_HOME") {
        Ok(d) => PathBuf::from(d),
        Err(_) => PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("sgw_seat_devices_{}", std::process::id())),
    };
    for set in [Set::Keyboard, Set::Pad, Set::PadStick, Set::Wheel] {
        for (button, day) in DAYS {
            let racing = day == 5;
            let b = bed(&base.join(format!("{set:?}/{day}")));
            plug(&b, set);
            click(&b.menu, button);
            click(&b.menu, "Single player");
            let at = format!("{set:?}, {button}");
            assert!(b.menu.get_lobby_open() && b.menu.get_lobby_solo(), "{at}");
            assert!(b.menu.get_lobby_name_states().row_data(0).unwrap() >= 0, "{at}: the player's row is shown");
            let first = match (day, set) {
                (1, Set::Pad | Set::PadStick) => "Microsoft X-Box 360 pad",
                (5, Set::PadStick) => "Logitech Extreme 3D",
                (5, Set::Wheel) => "Logitech G29 Driving Force Racing Wheel",
                _ => "Keyboard and mouse",
            };
            assert_eq!(who(&b.menu, 0), first, "{at}");
            let trouble = b.menu.get_lobby().trouble.to_string();
            assert!(!trouble.contains("Nobody plays") && !trouble.contains("needs at least"), "{at}: {trouble}");
            let mut want = vec!["Keyboard and mouse".to_string()];
            if matches!(set, Set::Pad | Set::PadStick) {
                want.push("Microsoft X-Box 360 pad".into());
            }
            if racing && matches!(set, Set::PadStick) {
                want.push("Logitech Extreme 3D".into());
            }
            if racing && matches!(set, Set::Wheel) {
                want.push("Logitech G29 Driving Force Racing Wheel".into());
            }
            if let Some(k) = want.iter().position(|w| w == first) {
                want.rotate_left(k);
            }
            assert_eq!(offered(&b, 0), want, "{at}");
            assert_eq!(who(&b.menu, 0), first, "{at}: once round, back where it started");
            let other = match set {
                Set::PadStick => Some(STICK),
                Set::Wheel => Some(WHEEL),
                _ => None,
            };
            if let Some(dev) = other {
                for n in ["a", "down", "start", "rs", "b"] {
                    b.pads.press(dev, n);
                    b.ctl.pump();
                    assert!(b.menu.get_lobby_open(), "{at}: {n} on the {dev} closes nothing");
                }
                let w = who(&b.menu, 0);
                if racing {
                    assert_ne!(w, "Keyboard and mouse", "{at}: the {dev} took the seat");
                } else {
                    assert_eq!(w, first, "{at}: the {dev} is ignored");
                    assert_eq!(b.menu.get_lobby().pad_seen, "", "{at}");
                }
            }
            assert!(!b.menu.get_lobby().ok_enabled, "{at}");
            b.menu.invoke_lobby_name(0, "Ann".into());
            b.menu.invoke_lobby_colour(0, 0);
            assert!(b.menu.get_lobby().ok_enabled, "{at}: {}", b.menu.get_lobby().trouble);
            click(&b.menu, "Start");
            let log = b.fake.log.borrow();
            assert_eq!(log.len(), 1, "{at}: Start starts the game");
            let plan = plan_of(&log[0]);
            assert_eq!(plan.seats[0].kind, "here", "{at}");
            assert_eq!(plan.seats[0].name, "Ann", "{at}");
            let dev = &plan.seats[0].device;
            match (racing, set) {
                (true, Set::PadStick) => assert_eq!(dev, STICK_NODE, "{at}"),
                (true, Set::Wheel) => assert_eq!(dev, WHEEL, "{at}: no node id known: as listed"),
                (false, Set::Pad | Set::PadStick) if day == 1 => assert_ne!(dev, "keyboard", "{at}"),
                _ => assert_eq!(dev, "keyboard", "{at}"),
            }
        }
    }

    let b = bed(&base.join("padpress"));
    plug(&b, Set::PadStick);
    click(&b.menu, "Saturday Sim Racing");
    click(&b.menu, "Single player");
    for n in ["a", "a", "left", "left", "right", "right", "right", "a"] {
        b.pads.press(XBOX, n);
        b.ctl.pump();
        assert!(b.menu.get_lobby_name_states().row_data(0).unwrap() >= 0, "after {n}: the row stays");
        assert!(!b.menu.get_lobby().trouble.contains("Nobody plays"), "after {n}");
    }

    let b = bed(&base.join("menu"));
    plug(&b, Set::PadStick);
    for n in ["a", "down", "right", "rs", "a"] {
        b.pads.press(STICK, n);
        b.ctl.pump();
    }
    assert!(!b.menu.get_choice_open() && !b.menu.get_lobby_open(), "the stick opened nothing");
    assert_eq!(b.menu.get_pad_rings().row_count(), 0, "the stick put no ring on the menu");
    assert!(b.fake.log.borrow().is_empty());
    b.pads.press(XBOX, "a");
    b.ctl.pump();
    assert!(b.menu.get_choice_open(), "the pad's A opens today's game");

    for (button, racing) in [("Saturday Sim Racing", true), ("Wednesday Kramnik Chess", false)] {
        let b = bed(&base.join(format!("multi/{racing}")));
        plug(&b, Set::PadStick);
        click(&b.menu, button);
        click(&b.menu, "Multiplayer");
        b.menu.invoke_lobby_mode(2);
        b.ctl.pump();
        let all = offered(&b, 1);
        assert_eq!(all.iter().any(|w| w == "Logitech Extreme 3D"), racing, "{button}: {all:?}");
        assert!(all.iter().any(|w| w == "Microsoft X-Box 360 pad"), "{button}: {all:?}");
    }
}
