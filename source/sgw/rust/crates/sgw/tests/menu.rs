// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use std::cell::RefCell;
use std::io;
use std::path::PathBuf;
use std::rc::Rc;

use i_slint_backend_testing::ElementHandle;
use iq_sgwplay::pads::SharedPads;
use iq_sgwplay::seats::{Plan, default_plan};
use sgw::week::{Child, Ctl, LaunchCmd, Menu, Spawner, Week, build_menu_with};
use slint::{ComponentHandle, Model};

struct FakeChild(Rc<RefCell<bool>>);

impl Child for FakeChild {
    fn running(&mut self) -> bool {
        *self.0.borrow()
    }
}

#[derive(Clone, Default)]
struct Fake {
    log: Rc<RefCell<Vec<LaunchCmd>>>,
    alive: Rc<RefCell<bool>>,
}

impl Spawner for Fake {
    fn spawn(&self, cmd: &LaunchCmd) -> io::Result<Box<dyn Child>> {
        self.log.borrow_mut().push(cmd.clone());
        *self.alive.borrow_mut() = true;
        Ok(Box::new(FakeChild(self.alive.clone())))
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

fn has(menu: &Menu, label: &str) -> bool {
    ElementHandle::find_by_accessible_label(menu, label).next().is_some()
}

struct Bed {
    fake: Fake,
    pads: SharedPads,
    menu: Menu,
    ctl: Ctl,
    _t: slint::Timer,
}

fn bed(home: &PathBuf, root: Option<PathBuf>) -> Bed {
    std::fs::create_dir_all(home).unwrap();
    unsafe { iq_common::test_support::isolate_home(home) };
    unsafe { std::env::set_var("XDG_CONFIG_HOME", home.join(".config")) };
    let fake = Fake::default();
    let pads = SharedPads::new();
    let week = Week::new(Box::new(fake.clone()), PathBuf::from("/fake/path/sgw"), root);
    let (menu, t, ctl) = build_menu_with(week, Box::new(pads.clone()), false);
    menu.show().unwrap();
    Bed { fake, pads, menu, ctl, _t: t }
}

fn plan_of(cmd: &LaunchCmd) -> Plan {
    let json = &cmd.env.iter().find(|(k, _)| k == "SGW_PLAN").expect("SGW_PLAN in the environment").1;
    Plan::from_json(json).expect("a plan")
}

#[test]
fn the_lobby_is_the_way_into_every_game() {
    i_slint_backend_testing::init_no_event_loop();
    unsafe { std::env::set_var("SGW_TODAY", "WED") };
    unsafe { std::env::set_var("SGW_NAME", "Ann") };
    unsafe { std::env::set_var("SGW_SCREENS", "4") };
    let base = match std::env::var("SGW_TEST_HOME") {
        Ok(d) => PathBuf::from(d),
        Err(_) => PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("sgw_menu_lobby_{}", std::process::id())),
    };
    std::fs::create_dir_all(&base).unwrap();

    {
        let b = bed(&base.join("wed"), Some(PathBuf::from("/fake/suite")));
        click(&b.menu, "Wednesday Kramnik Chess");
        assert!(b.menu.get_choice_open() && !b.menu.get_lobby_open(), "first single player or multiplayer");
        click(&b.menu, "Multiplayer");
        assert!(b.fake.log.borrow().is_empty(), "no spawn before Start");
        assert!(b.menu.get_lobby_open());
        assert_eq!(b.menu.get_lobby().title, "Kramnik Chess: multiplayer");
        assert!(b.menu.get_lobby_setup().choose && b.menu.get_lobby().ok_text.is_empty());
        host_here(&b.menu);
        assert_eq!(b.menu.get_lobby().title, "Kramnik Chess: who is playing");
        let l = b.menu.get_lobby();
        assert!(b.menu.get_lobby_setup().on && l.modes.row_count() == 0 && l.ok_text == "Next");
        b.pads.plug("/dev/pad1", "Pad One");
        b.pads.plug("/dev/pad2", "Pad Two");
        b.ctl.pump();
        b.menu.invoke_lobby_setup_act("add-here".into(), -1, 0, "".into());
        b.ctl.pump();
        assert!(!b.menu.get_lobby().ok_enabled, "{}", b.menu.get_lobby().trouble);
        assert!(b.menu.get_lobby().trouble.contains("Type a name in each highlighted box"), "{}", b.menu.get_lobby().trouble);
        assert_eq!(b.menu.get_lobby_ok_why(), "Next needs a name for You; a name for Player 2.");
        assert_eq!(b.menu.get_lobby_setup().add_here.as_str(), "+ Someone on this PC to watch", "chess seats two");
        click(&b.menu, "Next");
        assert!(b.menu.get_lobby_setup().on, "no names: still the rows");
        b.menu.invoke_lobby_setup_act("name".into(), 0, 0, "Ann".into());
        b.menu.invoke_lobby_setup_act("name".into(), 1, 0, "Bo".into());
        b.menu.invoke_lobby_setup_act("colour".into(), 1, 4, "".into());
        let row1: Vec<i32> = b.menu.get_lobby_setup().rows.row_data(1).unwrap().colours.iter().collect();
        assert_eq!(row1, [-1, 3, -1, -1, -1, -1, -1], "Bo's colour shown, no choice");
        assert!(b.menu.get_lobby().ok_enabled, "{}", b.menu.get_lobby().trouble);
        click(&b.menu, "Next");
        let l = b.menu.get_lobby();
        assert_eq!(l.modes.row_count(), 0, "PO 12-19: the way was chosen first");
        assert_eq!((l.mode, l.ok_text.as_str()), (1, "Start"));
        assert!(b.fake.log.borrow().is_empty(), "no spawn before Start");
        click(&b.menu, "Start");
        let log = b.fake.log.borrow();
        assert_eq!(log.len(), 1, "one spawn");
        assert_eq!((log[0].program.as_path(), log[0].args.as_slice()), (PathBuf::from("/fake/path/sgw").as_path(), &["chess".to_string()][..]));
        let named = plan_of(&log[0]);
        assert_eq!(named.seats.iter().map(|s| (s.name.as_str(), s.colour.as_str())).collect::<Vec<_>>(), vec![("Ann", "orange"), ("Bo", "sky")], "the game gets each player's name and colour");
        assert_eq!(iq_sgwplay::me::load(), iq_sgwplay::me::Me { name: "Ann".into(), colour: "orange".into() }, "PO 12-17: remembered for next time");
        assert!(log[0].env.contains(&("SGW_ROOT".to_string(), "/fake/suite".to_string())));
        let plan = plan_of(&log[0]);
        assert_eq!(plan.game, "kramnikchess");
        assert_eq!(plan.mode, "local");
        let pads: Vec<_> = plan.seats.iter().filter(|s| s.kind == "here" && s.device == "/dev/pad1").collect();
        assert_eq!(pads.len(), 1, "{plan:?}");
        assert!(plan.seats.iter().all(|s| s.device != "/dev/pad2"));
        assert!(!b.menu.get_lobby_open(), "the lobby closed");
        assert!(base.join("wed/.config/sgw/lobby_kramnikchess.json").is_file());
        click(&b.menu, "Wednesday Kramnik Chess");
        assert!(!b.menu.get_lobby_open() && !b.menu.get_choice_open());
        assert_eq!(b.fake.log.borrow().len(), 1);
    }

    {
        let b = bed(&base.join("mon"), None);
        click(&b.menu, "Monday Poker");
        click(&b.menu, "Multiplayer");
        host_here(&b.menu);
        b.pads.plug("/dev/pad1", "Pad One");
        b.pads.plug("/dev/pad2", "Pad Two");
        b.ctl.pump();
        b.menu.invoke_lobby_setup_act("add-here".into(), -1, 0, "".into());
        b.menu.invoke_lobby_setup_act("add-here".into(), -1, 0, "".into());
        assert!(!b.menu.get_lobby().ok_enabled, "{}", b.menu.get_lobby().trouble);
        for (i, n) in ["Ann", "Bo", "Cy"].iter().enumerate() {
            b.menu.invoke_lobby_setup_act("name".into(), i as i32, 0, (*n).into());
            b.menu.invoke_lobby_setup_act("colour".into(), i as i32, i as i32, "".into());
        }
        b.ctl.pump();
        click(&b.menu, "Next");
        click(&b.menu, "Start");
        let log = b.fake.log.borrow();
        assert_eq!(log.len(), 1, "{}", b.menu.get_lobby().trouble);
        assert_eq!(log[0].args, ["poker"]);
        let named = plan_of(&log[0]);
        assert_eq!(named.seats.iter().filter(|s| s.kind == "here").map(|s| (s.name.as_str(), s.colour.as_str())).collect::<Vec<_>>(), vec![("Ann", "orange"), ("Bo", "sky"), ("Cy", "yellow")]);
        let plan = plan_of(&log[0]);
        let devs: Vec<&str> = plan.seats.iter().filter(|s| s.kind == "here").map(|s| s.device.as_str()).collect();
        assert_eq!(devs, ["keyboard", "/dev/pad1", "/dev/pad2"], "{plan:?}");
    }

    {
        let b = bed(&base.join("just"), None);
        click(&b.menu, "Wednesday Kramnik Chess");
        click(&b.menu, "Multiplayer");
        assert!(b.menu.get_lobby_open());
        assert!(!has(&b.menu, "Just play (one person against the computer)"));
    }

    {
        let b = bed(&base.join("cancel"), None);
        let before = b.menu.window().size();
        click(&b.menu, "Wednesday Kramnik Chess");
        click(&b.menu, "Multiplayer");
        assert!(b.menu.get_lobby_open());
        assert!(b.menu.window().size().height > before.height);
        click(&b.menu, "Cancel");
        assert!(!b.menu.get_lobby_open());
        assert!(b.fake.log.borrow().is_empty());
        assert_eq!(b.menu.window().size(), before);
        assert!(has(&b.menu, "Friday Bridge"));
        click(&b.menu, "Wednesday Kramnik Chess");
        click(&b.menu, "Multiplayer");
        b.pads.plug("/dev/pad1", "Pad One");
        b.ctl.pump();
        b.pads.press("/dev/pad1", "b");
        b.ctl.pump();
        assert!(!b.menu.get_lobby_open());
        assert!(b.fake.log.borrow().is_empty());
    }

    {
        let root = base.join("fri/suite");
        std::fs::create_dir_all(root.join("bin")).unwrap();
        let b = bed(&base.join("fri/home"), Some(root.clone()));
        click(&b.menu, "Friday Bridge");
        click(&b.menu, "Multiplayer");
        host_here(&b.menu);
        assert_eq!(b.menu.get_lobby().title, "Bridge: who is playing");
        b.menu.invoke_lobby_setup_act("name".into(), 0, 0, "Ann".into());
        b.menu.invoke_lobby_setup_act("colour".into(), 0, 0, "".into());
        click(&b.menu, "Next");
        b.menu.invoke_lobby_mode(1);
        b.ctl.pump();
        click(&b.menu, "Start");
        let log = b.fake.log.borrow();
        assert_eq!(log.len(), 1);
        assert_eq!((log[0].program.to_string_lossy().into_owned(), log[0].args.clone()), ("/fake/path/sgw".to_string(), vec!["bridge".to_string()]));
        let plan = plan_of(&log[0]);
        assert_eq!((plan.game.as_str(), plan.seats.len()), ("bridgeiq", 4));

        let b = bed(&base.join("fri/home2"), None);
        click(&b.menu, "Friday Bridge");
        click(&b.menu, "Multiplayer");
        host_here(&b.menu);
        b.menu.invoke_lobby_setup_act("name".into(), 0, 0, "Ann".into());
        click(&b.menu, "Next");
        b.menu.invoke_lobby_mode(1);
        b.ctl.pump();
        click(&b.menu, "Start");
        let log = b.fake.log.borrow();
        assert_eq!(log.len(), 1, "no suite folder needed: {}", b.menu.get_status());
        assert_eq!(log[0].args, vec!["bridge".to_string()]);
    }
    todays_game_is_selected(&base);
    single_player_or_multiplayer(&base);
    flight_sims_on_sunday(&base);
    about_is_on_the_week_window(&base);
    the_pad_drives_the_week_window(&base);
    the_pads_are_the_games_while_it_runs(&base);
    the_analysis_model_switch(&base);
    text_size_on_the_week_window(&base);
    head_tracker_box(&base);
    no_racing_picture_chooser(&base);
}

fn todays_game_is_selected(base: &PathBuf) {
    let b = bed(&base.join("today"), None);
    assert_eq!(b.menu.get_selected(), 2);
    assert_eq!(b.menu.get_days().row_count(), 7, "Monday to Sunday");
    assert!(has(&b.menu, "Sunday Flight Sim"));
    assert!(!has(&b.menu, "Sunday Combat Flight Sim 1940"));
    for d in b.menu.get_days().iter() {
        assert!(d.note.is_empty(), "{} has a note: {}", d.game, d.note);
        assert!(!d.note.contains("later") && !d.game.contains("1950"));
    }
    assert!(has(&b.menu, "Developer build (no release date)") || b.menu.get_release().starts_with("Release "), "{}", b.menu.get_release());
    let w = b.menu.window();
    use slint::platform::{Key, WindowEvent};
    w.dispatch_event(WindowEvent::KeyPressed { text: Key::RightArrow.into() });
    w.dispatch_event(WindowEvent::KeyReleased { text: Key::RightArrow.into() });
    assert_eq!(b.menu.get_selected(), 3, "the arrows move the choice");
    w.dispatch_event(WindowEvent::KeyPressed { text: Key::LeftArrow.into() });
    w.dispatch_event(WindowEvent::KeyReleased { text: Key::LeftArrow.into() });
    for k in [Key::DownArrow, Key::UpArrow] {
        w.dispatch_event(WindowEvent::KeyPressed { text: k.into() });
        w.dispatch_event(WindowEvent::KeyReleased { text: k.into() });
        assert_eq!(b.menu.get_selected(), 2, "Up and Down stay on the day");
    }
    for (i, d) in sgw::week::WEEK.iter().enumerate() {
        let e = ElementHandle::find_by_accessible_label(&b.menu, &format!("{} {}", d.day, d.game)).next().unwrap();
        let (p, s) = (e.absolute_position(), e.size());
        assert!(s.width >= 100.0 && s.height >= 200.0, "{} cell {s:?}", d.day);
        let pos = slint::LogicalPosition::new(p.x + s.width / 2.0, p.y + s.height * 0.4);
        w.dispatch_event(WindowEvent::PointerMoved { position: pos });
        w.dispatch_event(WindowEvent::PointerPressed { position: pos, button: slint::platform::PointerEventButton::Left });
        w.dispatch_event(WindowEvent::PointerReleased { position: pos, button: slint::platform::PointerEventButton::Left });
        assert_eq!(b.menu.get_selected(), i as i32, "a click on the drawing in {}'s cell reaches it", d.day);
        assert!(!b.menu.get_flight_open(), "{}: no flight sim chooser", d.day);
        assert!(b.menu.get_choice_open(), "{}'s click opens its choice", d.day);
        b.menu.invoke_choice_cancel();
    }
    b.menu.set_selected(2);
    w.dispatch_event(WindowEvent::KeyPressed { text: Key::Return.into() });
    w.dispatch_event(WindowEvent::KeyReleased { text: Key::Return.into() });
    assert!(b.menu.get_choice_open(), "Enter plays the selected game");
    assert_eq!(b.menu.get_choice_title(), "Kramnik Chess");
    text_key(&b.menu, "m");
    assert!(b.menu.get_lobby_open(), "M: multiplayer");
    assert_eq!(b.menu.get_lobby().title, "Kramnik Chess: multiplayer");
    assert_eq!(sgw::week::default_selection(6), 6);
}

fn exec_file(p: &PathBuf) {
    use std::os::unix::fs::PermissionsExt;
    std::fs::create_dir_all(p.parent().unwrap()).unwrap();
    std::fs::write(p, "#!/bin/sh\n").unwrap();
    std::fs::set_permissions(p, std::fs::Permissions::from_mode(0o755)).unwrap();
}

fn solo_start(b: &Bed) {
    assert!(b.menu.get_lobby_open() && b.menu.get_lobby_solo(), "Single player asks for a name and a colour first");
    assert!(b.menu.get_lobby().title.ends_with(": single player"), "{}", b.menu.get_lobby().title);
    let before = b.fake.log.borrow().len();
    click(&b.menu, "Start");
    assert_eq!(b.fake.log.borrow().len(), before, "nothing starts before the name and colour");
    assert!(!b.menu.get_lobby().ok_enabled);
    assert!(b.menu.get_lobby_ok_why().starts_with("Start needs a name for "), "{}", b.menu.get_lobby_ok_why());
    assert!(!has(&b.menu, "Just play (one person against the computer)"));
    assert!(has(&b.menu, "Start"));
    b.menu.invoke_lobby_name(0, "Ann".into());
    b.menu.invoke_lobby_colour(0, 0);
    assert!(b.menu.get_lobby().ok_enabled, "{}", b.menu.get_lobby().trouble);
    assert_eq!(b.menu.get_lobby_ok_why(), "");
    click(&b.menu, "Start");
    assert_eq!(b.fake.log.borrow().len(), before + 1, "Start starts the game");
}

fn solo_start_remembered(b: &Bed) {
    assert!(b.menu.get_lobby_open() && b.menu.get_lobby_solo());
    assert!(b.menu.get_lobby().ok_enabled, "{}", b.menu.get_lobby().trouble);
    assert_eq!(b.menu.get_lobby().rows.row_data(0).unwrap().name, "Ann");
    let before = b.fake.log.borrow().len();
    click(&b.menu, "Start");
    assert_eq!(b.fake.log.borrow().len(), before + 1, "Start starts the game");
}

fn text_key(menu: &Menu, t: &str) {
    use slint::platform::WindowEvent;
    menu.window().dispatch_event(WindowEvent::KeyPressed { text: t.into() });
    menu.window().dispatch_event(WindowEvent::KeyReleased { text: t.into() });
}

fn after_guard() -> std::time::Instant {
    std::time::Instant::now() + sgw::week::CHOICE_GUARD + std::time::Duration::from_millis(50)
}

fn just_play_plan(day: usize) -> Plan {
    let mut want = default_plan(&sgw::suite_lobby::rules_for(day).unwrap());
    want.name = "Ann".into();
    want.seats[0].name = "Ann".into();
    want.seats[0].colour = "orange".into();
    want
}

fn single_player_or_multiplayer(base: &PathBuf) {
    use slint::platform::Key;
    let b = bed(&base.join("choice/all"), None);
    for d in sgw::week::WEEK.iter() {
        click(&b.menu, &format!("{} {}", d.day, d.game));
        assert!(!b.menu.get_flight_open(), "{}", d.game);
        assert!(b.menu.get_choice_open() && !b.menu.get_lobby_open(), "{}", d.game);
        assert_eq!(b.menu.get_choice_title(), d.title(), "the game's name");
        assert_eq!(b.menu.get_choice_focus(), 0, "Single player is the default");
        assert!(has(&b.menu, "Single player") && has(&b.menu, "Multiplayer"));
        key(&b.menu, Key::Escape);
        assert!(!b.menu.get_choice_open() && !b.menu.get_lobby_open());
    }
    assert!(b.fake.log.borrow().is_empty());

    let b = bed(&base.join("choice/enter"), None);
    click(&b.menu, "Wednesday Kramnik Chess");
    key(&b.menu, Key::Return);
    solo_start(&b);
    {
        let log = b.fake.log.borrow();
        assert_eq!(log.len(), 1);
        assert_eq!(log[0].args, ["chess"]);
        assert_eq!(plan_of(&log[0]), just_play_plan(2));
    }
    assert!(!b.menu.get_choice_open() && !b.menu.get_lobby_open());
    assert!(!base.join("choice/enter/.config/sgw/lobby_kramnikchess.json").exists(), "no plan saved");
    assert!(base.join("choice/enter/.config/sgw/me.json").exists());
    click(&b.menu, "Friday Bridge");
    click(&b.menu, "Single player");
    solo_start_remembered(&b);
    assert_eq!(plan_of(b.fake.log.borrow().last().unwrap()), just_play_plan(4));
    click(&b.menu, "Monday Poker");
    text_key(&b.menu, "s");
    solo_start_remembered(&b);
    assert_eq!(plan_of(b.fake.log.borrow().last().unwrap()), just_play_plan(0));
    assert_eq!(b.fake.log.borrow().len(), 3);

    let b = bed(&base.join("choice/multi"), None);
    click(&b.menu, "Wednesday Kramnik Chess");
    key(&b.menu, Key::RightArrow);
    assert_eq!(b.menu.get_choice_focus(), 1);
    key(&b.menu, Key::LeftArrow);
    assert_eq!(b.menu.get_choice_focus(), 0);
    key(&b.menu, Key::Tab);
    assert_eq!(b.menu.get_choice_focus(), 1, "Tab moves the focus");
    key(&b.menu, Key::Return);
    assert!(b.menu.get_lobby_open() && !b.menu.get_choice_open());
    assert_eq!(b.menu.get_lobby().title, "Kramnik Chess: multiplayer");
    assert!(!has(&b.menu, "Just play (one person against the computer)"), "PO 12-14: gone");
    click(&b.menu, "Cancel");
    click(&b.menu, "Wednesday Kramnik Chess");
    assert_eq!(b.menu.get_choice_focus(), 0, "remembers nothing: Single player again");
    text_key(&b.menu, "m");
    assert!(b.menu.get_lobby_open());
    click(&b.menu, "Cancel");
    click(&b.menu, "Wednesday Kramnik Chess");
    click(&b.menu, "Back");
    assert!(!b.menu.get_choice_open() && !b.menu.get_lobby_open(), "Back closes it");
    assert!(b.fake.log.borrow().is_empty());

    let b = bed(&base.join("choice/pad"), None);
    b.pads.plug("/dev/pad1", "Pad One");
    b.ctl.pump();
    b.pads.press("/dev/pad1", "a");
    b.pads.press("/dev/pad1", "a");
    b.ctl.pump();
    assert!(b.menu.get_choice_open(), "today's game (Wednesday) asks first");
    assert!(b.fake.log.borrow().is_empty() && !b.menu.get_lobby_open(), "a doubled A starts nothing");
    b.ctl.pump();
    let single = ElementHandle::find_by_accessible_label(&b.menu, "Single player")
        .find(|e| e.accessible_role() == Some(i_slint_backend_testing::AccessibleRole::Button))
        .unwrap();
    let p = single.absolute_position();
    let rings: Vec<String> = b.menu.get_pad_rings().iter().map(|r| format!("{},{}", r.x, r.y)).collect();
    assert_eq!(rings, [format!("{},{}", p.x.round(), p.y.round())], "the ring starts on Single player");
    b.pads.press("/dev/pad1", "a");
    b.ctl.pump_at(after_guard());
    assert!(b.menu.get_lobby_open() && b.menu.get_lobby_solo(), "A after the guard: Single player's form");
    assert!(b.fake.log.borrow().is_empty());
    for n in ["a", "y"] {
        b.pads.press("/dev/pad1", n);
    }
    b.ctl.pump_at(after_guard());
    let board = b.menu.get_lobby_board();
    assert!(board.open && board.labels.row_count() == iq_pad::letters::N_KEYS && board.sel == 0, "the board is shown over the form: {}", board.title);
    b.menu.invoke_lobby_board_pick(1);
    b.ctl.pump_at(after_guard());
    assert_eq!(b.menu.get_lobby_board().text.as_str(), "B_");
    for n in ["b", "left", "a", "y", "x"] {
        b.pads.press("/dev/pad1", n);
    }
    b.ctl.pump_at(after_guard());
    assert!(!b.menu.get_lobby_board().open, "Y is done");
    assert!(b.menu.get_lobby().ok_enabled, "{}", b.menu.get_lobby().trouble);
    b.pads.press("/dev/pad1", "start");
    b.ctl.pump_at(after_guard());
    {
        let log = b.fake.log.borrow();
        assert_eq!(log.len(), 1, "Start on the pad starts it");
        let p = plan_of(&log[0]);
        assert_eq!((p.seats[0].name.as_str(), p.seats[0].colour.as_str(), p.seats[0].device.as_str()), ("A", "sky", "/dev/pad1"), "PO 12-17: orange from the start, X the next: {p:?}");
    }
    assert!(!b.menu.get_choice_open());
    let b = bed(&base.join("choice/pad2"), None);
    b.pads.plug("/dev/pad1", "Pad One");
    click(&b.menu, "Friday Bridge");
    b.pads.press("/dev/pad1", "b");
    b.ctl.pump();
    assert!(!b.menu.get_choice_open() && !b.menu.get_lobby_open(), "B closes the choice");
    click(&b.menu, "Friday Bridge");
    b.pads.press("/dev/pad1", "right");
    b.pads.press("/dev/pad1", "a");
    b.ctl.pump_at(after_guard());
    assert!(b.menu.get_lobby_open(), "pad Multiplayer opens the lobby");
    assert_eq!(b.menu.get_lobby().title, "Bridge: multiplayer");
    assert!(b.fake.log.borrow().is_empty());
}

fn key(menu: &Menu, k: slint::platform::Key) {
    use slint::platform::WindowEvent;
    menu.window().dispatch_event(WindowEvent::KeyPressed { text: k.into() });
    menu.window().dispatch_event(WindowEvent::KeyReleased { text: k.into() });
}

fn flight_sims_on_sunday(base: &PathBuf) {
    use slint::platform::Key;
    assert!(!sgw::week::FLIGHT_CHOOSER, "the chooser is switched off");
    let root = base.join("fly1/suite");
    exec_file(&root.join("SUN/bob-run.sh"));
    exec_file(&root.join("SUN/kaw-run.sh"));
    let b = bed(&base.join("fly1/home"), Some(root.clone()));
    for d in [6, 0] {
        b.menu.set_selected(d);
        key(&b.menu, Key::Return);
        assert!(!b.menu.get_flight_open() && b.menu.get_choice_open(), "Enter on day {d}: its choice");
        key(&b.menu, Key::Escape);
    }
    click(&b.menu, "Sunday Flight Sim");
    assert!(!b.menu.get_flight_open() && b.menu.get_choice_open(), "Combat Flight Sim 1940: single player or multiplayer");
    assert_eq!(b.menu.get_choice_title(), "Combat Flight Sim 1940");
    for gone in ["1950", "1960-1990", "later version", "which one?"] {
        assert!(!has(&b.menu, gone) && !has(&b.menu, &format!("Combat Flight Sim {gone}")), "{gone} shown");
    }
    click(&b.menu, "Multiplayer");
    assert!(b.menu.get_lobby_open());
    host_here(&b.menu);
    assert_eq!(b.menu.get_lobby().title, "Combat Flight Sim 1940: who is playing");
    click(&b.menu, "Next");
    assert!(b.menu.get_lobby_setup().on, "nothing goes on before the name");
    b.menu.invoke_lobby_setup_act("name".into(), 0, 0, "Ann".into());
    click(&b.menu, "Next");
    b.menu.invoke_lobby_mode(1);
    b.ctl.pump();
    click(&b.menu, "Start");
    let log = b.fake.log.borrow();
    assert_eq!(log.len(), 1);
    assert_eq!(log[0].args, ["flight", "bob"]);
    assert!(log[0].env.iter().any(|(k, _)| k == "SGW_PLAN"));
}

fn about_is_on_the_week_window(base: &PathBuf) {
    let b = bed(&base.join("about"), None);
    assert!(!has(&b.menu, "About Serious Games Week"));
    let before = b.menu.window().size();
    click(&b.menu, "About");
    assert!(b.menu.get_about_open());
    assert!(b.menu.window().size().height > before.height, "the window grows to show the About text whole");
    assert!(has(&b.menu, "About Serious Games Week"));
    assert!(ElementHandle::find_by_element_type_name(&b.menu, "AboutSlint").next().is_some(), "AboutSlint is shown");
    click(&b.menu, "Close");
    assert!(!b.menu.get_about_open());
    assert_eq!(b.menu.window().size(), before, "and back to the week's size");
}

fn text_size_on_the_week_window(base: &PathBuf) {
    let b = bed(&base.join("textsize"), None);
    unsafe { std::env::set_var("XDG_CONFIG_HOME", base.join("textsize/.config")) };
    let w = b.menu.window();
    let (s0, l0) = (w.scale_factor(), w.size().to_logical(w.scale_factor()));
    let p0 = w.size();
    b.menu.invoke_text_size(1);
    assert!((w.scale_factor() - s0 * 1.1).abs() < 1e-3, "Ctrl+plus: {}", w.scale_factor());
    let l1 = w.size().to_logical(w.scale_factor());
    assert!((l1.width - l0.width).abs() < 2.0 && (l1.height - l0.height).abs() < 2.0, "logical {l0:?} -> {l1:?}");
    assert!(w.size().width > p0.width, "the window grows with the text");
    for _ in 0..8 {
        b.menu.invoke_text_size(1);
    }
    assert!((w.scale_factor() - s0 * 1.6).abs() < 1e-3, "at most x1.6: {}", w.scale_factor());
    assert_eq!(std::fs::read_to_string(base.join("textsize/.config/sgw/text_size_week")).unwrap().trim(), "1.6");
    b.menu.invoke_text_size(0);
    assert!((w.scale_factor() - s0).abs() < 1e-3);

    use slint::platform::{Key, WindowEvent};
    let ctrl = |t: &str| {
        let c: slint::SharedString = char::from(Key::Control).to_string().into();
        w.dispatch_event(WindowEvent::KeyPressed { text: c.clone() });
        text_key(&b.menu, t);
        w.dispatch_event(WindowEvent::KeyReleased { text: c });
    };
    click(&b.menu, "About");
    ctrl("=");
    assert!((w.scale_factor() - s0 * 1.1).abs() < 1e-3, "Ctrl+= over the About box: {}", w.scale_factor());
    ctrl("0");
    assert!((w.scale_factor() - s0).abs() < 1e-3);
    let f11 = char::from(Key::F11).to_string();
    text_key(&b.menu, &f11);
    assert!(w.is_fullscreen() && b.menu.get_full_on(), "F11 over the About box");
    text_key(&b.menu, &f11);
    assert!(!w.is_fullscreen() && !b.menu.get_full_on());
    click(&b.menu, "Close");
    click(&b.menu, "Global settings");
    click(&b.menu, "Larger text");
    assert!((w.scale_factor() - s0 * 1.1).abs() < 1e-3, "the Larger text button");
    ctrl("-");
    assert!((w.scale_factor() - s0).abs() < 1e-3, "Ctrl+- over Global settings");
    click(&b.menu, "Larger text");
    click(&b.menu, "Smaller text");
    assert!((w.scale_factor() - s0).abs() < 1e-3, "the Smaller text button");
    click(&b.menu, "Full screen");
    assert!(w.is_fullscreen() && has(&b.menu, "Window"), "the Full screen button");
    assert!(std::fs::read_to_string(base.join("textsize/.config/sgw/window_week")).unwrap().contains("full=1"), "kept");
    click(&b.menu, "Window");
    assert!(!w.is_fullscreen());
    b.menu.set_gs_open(false);
}

fn the_pad_drives_the_week_window(base: &PathBuf) {
    let press = |b: &Bed, names: &[&str]| {
        for n in names {
            b.pads.press("/dev/pad1", n);
        }
        b.ctl.pump();
    };
    let ring = |b: &Bed| -> Vec<String> { b.menu.get_pad_rings().iter().map(|r| format!("{},{}", r.x, r.y)).collect() };
    let b = bed(&base.join("pad"), Some(PathBuf::from("/fake/suite")));
    assert_eq!(b.menu.get_pad_hint(), "", "no pad line without a pad");
    b.pads.plug("/dev/pad1", "Pad One");
    b.ctl.pump();
    assert!(ring(&b).is_empty(), "no ring before a pad is used");
    assert!(b.menu.get_pad_hint().contains(iq_pad::grid::HINT_OPEN), "B-14: the pad line says how to open the pick board");
    press(&b, &["right"]);
    assert_eq!(ring(&b).len(), 1);
    press(&b, &["a"]);
    assert!(b.menu.get_choice_open() && !b.menu.get_lobby_open());
    b.pads.press("/dev/pad1", "right");
    b.pads.press("/dev/pad1", "a");
    b.ctl.pump_at(after_guard());
    assert!(b.menu.get_lobby_open());
    assert_eq!(b.menu.get_lobby().title, "Go: multiplayer", "Thursday's game");
    assert!(ring(&b).is_empty(), "the lobby draws its own pad marks");
    click(&b.menu, "Cancel");
    let b = bed(&base.join("pad2"), Some(PathBuf::from("/fake/suite")));
    b.pads.plug("/dev/pad1", "Pad One");
    press(&b, &["right", "up"]);
    let at = |label: &str| {
        let e = ElementHandle::find_by_accessible_label(&b.menu, label).next().unwrap();
        let p = e.absolute_position();
        format!("{},{}", p.x.round(), p.y.round())
    };
    let mut seen = vec![];
    for _ in 0..6 {
        let r = ring(&b);
        if r == [at("About")] {
            break;
        }
        seen.extend(r);
        press(&b, &["right"]);
    }
    assert_eq!(ring(&b), [at("About")], "right along the top row reaches About");
    assert!(seen.contains(&at("Global settings")), "the pad passed Global settings: {seen:?}");
    press(&b, &["a"]);
    assert!(b.menu.get_about_open(), "About opened by pad");
    let close = ElementHandle::find_by_accessible_label(&b.menu, "Close").next().unwrap();
    let (p, _) = (close.absolute_position(), close.size());
    b.ctl.pump();
    assert_eq!(ring(&b), [format!("{},{}", p.x.round(), p.y.round())], "the ring is on Close");
    press(&b, &["b"]);
    assert!(!b.menu.get_about_open(), "B closes the About box");
    use iq_pad::screen::PadScreen;
    let b = bed(&base.join("pad2b"), Some(PathBuf::from("/fake/suite")));
    b.pads.plug("/dev/pad1", "Pad One");
    press(&b, &["right", "up"]);
    let exit = ElementHandle::find_by_accessible_label(&b.menu, "Exit all games").next().unwrap();
    let p = exit.absolute_position();
    b.ctl.pump();
    assert_eq!(ring(&b), [format!("{},{}", p.x.round(), p.y.round())], "up from Thursday: the ring is on Exit all games");
    press(&b, &["right", "a"]);
    assert!(b.menu.get_gs_open() && !b.menu.get_about_open(), "Global settings opened by pad");
    let labels: Vec<String> = sgw::weekpad::WeekPad { menu: &b.menu }.dialog().unwrap().points.into_iter().map(|p| p.label).collect();
    for l in ["AI analysis", "Head tracking", "Analysis: Online model", "Analysis: Local model (this PC)", "Close"] {
        assert!(labels.iter().any(|x| x == l), "{l} missing from {labels:?}");
    }
    let tab_ht = labels.iter().position(|l| l == "Head tracking").unwrap();
    sgw::weekpad::WeekPad { menu: &b.menu }.dialog_activate(0, &format!("dlg{tab_ht}"));
    assert_eq!(b.menu.get_gs_tab(), 1, "the pad switches the tab");
    press(&b, &["b"]);
    assert!(!b.menu.get_gs_open(), "B closes Global settings");
    let root = base.join("pad3/suite");
    exec_file(&root.join("SUN/bob-run.sh"));
    let b = bed(&base.join("pad3/home"), Some(root.clone()));
    b.menu.set_selected(6);
    b.pads.plug("/dev/pad1", "Pad One");
    {
        use iq_pad::screen::PadScreen;
        let mut wp = sgw::weekpad::WeekPad { menu: &b.menu };
        let start = wp.dialog_start().expect("the ring starts on Sunday's tile");
        let d = wp.dialog().unwrap();
        assert_eq!(d.points.iter().find(|p| p.id == start).map(|p| p.label.as_str()), Some("Sunday Flight Sim"));
        wp.dialog_activate(0, &start);
    }
    assert!(!b.menu.get_flight_open() && b.menu.get_choice_open(), "the pad goes straight to Combat Flight Sim 1940");
    assert_eq!(b.menu.get_choice_title(), "Combat Flight Sim 1940");
    assert!(b.fake.log.borrow().is_empty());
}

fn the_pads_are_the_games_while_it_runs(base: &PathBuf) {
    let grid = |b: &Bed| b.menu.get_pad_hint().contains("D-pad: choose square");
    let b = bed(&base.join("busy"), None);
    b.pads.plug("/dev/pad1", "Pad One");
    b.ctl.pump();
    b.pads.press("/dev/pad1", "rs");
    b.ctl.pump();
    assert!(grid(&b), "R3 opens the grid: {}", b.menu.get_pad_hint());
    click(&b.menu, "Wednesday Kramnik Chess");
    click(&b.menu, "Single player");
    solo_start(&b);
    assert_eq!(b.fake.log.borrow().len(), 1, "the game started");
    b.ctl.pump();
    assert!(!grid(&b), "the grid closed when the game started");
    for n in ["rs", "a", "right", "a", "a"] {
        b.pads.press("/dev/pad1", n);
    }
    b.ctl.pump_at(after_guard());
    b.ctl.pump_at(after_guard());
    assert!(!grid(&b), "no grid over the menu");
    assert!(!b.menu.get_choice_open() && !b.menu.get_lobby_open(), "nothing opened");
    assert_eq!(b.fake.log.borrow().len(), 1, "no second game");
    b.pads.press("/dev/pad1", "a");
    *b.fake.alive.borrow_mut() = false;
    b.ctl.pump_at(after_guard());
    assert!(!b.menu.get_choice_open(), "an A made in the game opens nothing");
    b.pads.press("/dev/pad1", "rs");
    b.ctl.pump();
    assert!(grid(&b), "R3 opens the grid again");
}

fn head_tracker_box(base: &PathBuf) {
    use iq_pad::screen::PadScreen;
    let root = base.join("ht");
    let _ = std::fs::remove_dir_all(&root);
    let home = root.join("home");
    let (sys, rules, bundle) = (root.join("sys"), root.join("rules"), root.join("bundle"));
    std::fs::create_dir_all(sys.join("bus/usb/devices/1-1")).unwrap();
    std::fs::write(sys.join("bus/usb/devices/1-1/idVendor"), "046d\n").unwrap();
    std::fs::create_dir_all(&rules).unwrap();
    std::fs::create_dir_all(bundle.join("share/udev")).unwrap();
    std::fs::write(bundle.join("share/udev/99-sgw-headtracker.rules"), "# fake rule\n").unwrap();
    let fake = root.join("fake-pkexec.sh");
    let rec = root.join("pkexec-args.txt");
    exec_file(&fake);
    std::fs::write(&fake, format!("#!/bin/sh\nfor a in \"$@\"; do printf '%s\\n' \"$a\" >> {}; done\ntouch {}/99-sgw-headtracker.rules\n", rec.display(), rules.display())).unwrap();
    let from = home.join("fwsrc");
    std::fs::create_dir_all(&from).unwrap();
    std::fs::write(from.join("fake5.fw.gz"), "fake").unwrap();
    std::fs::write(from.join("fake4.fw"), "fake").unwrap();
    let dl = home.join("dl");
    std::fs::create_dir_all(&dl).unwrap();
    std::fs::write(dl.join("setup.exe"), vec![7u8; 5000]).unwrap();
    unsafe {
        std::env::set_var("SGW_SYS_ROOT", &sys);
        std::env::set_var("SGW_UDEV_RULES_DIR", &rules);
        std::env::set_var("SGW_PKEXEC", &fake);
        std::env::set_var("SGW_HEADTRACKER_DIR", &bundle);
        std::env::set_var("SGW_FW_UNPACKER", root.join("no-such-unpacker"));
        std::env::set_var("SGW_FW_TMP", root.join("tmp"));
    }
    let b = bed(&home, Some(PathBuf::from("/fake/suite")));
    assert!(has(&b.menu, "Global settings") && has(&b.menu, "About"), "the button sits beside About");
    assert!(!has(&b.menu, "Head tracker") && !has(&b.menu, "Analysis: Online model"), "item 66: the old separate buttons are gone");
    let before = b.menu.window().size();
    click(&b.menu, "Global settings");
    assert!(b.menu.get_gs_open());
    assert!(b.menu.window().size().height > before.height, "the window grows like for About");
    click(&b.menu, "Head tracking");
    assert_eq!(b.menu.get_gs_tab(), 1);
    assert_eq!(b.menu.get_ht_summary(), "Missing: no head tracker found (plug it in); USB access (press Allow USB access); the firmware (press Get the firmware).");
    assert!(has(&b.menu, &b.menu.get_ht_summary()), "the summary line is shown");
    assert_eq!(b.menu.get_ht_plugged(), "Head tracker plugged in: no");
    assert_eq!(b.menu.get_ht_access(), "USB access allowed: no");
    assert_eq!(b.menu.get_ht_firmware(), "Firmware present: no");
    assert!(b.menu.get_ht_help().contains("unplug the head tracker and plug it in again"));

    click(&b.menu, "Allow USB access");
    let args: Vec<String> = std::fs::read_to_string(&rec).unwrap().lines().map(String::from).collect();
    assert_eq!(args.len(), 3, "{args:?}");
    assert_eq!((args[0].as_str(), args[1].as_str()), ("sh", "-c"));
    assert_eq!(
        args[2],
        format!("install -m 644 '{}/share/udev/99-sgw-headtracker.rules' /etc/udev/rules.d/99-sgw-headtracker.rules && udevadm control --reload && udevadm trigger", bundle.display())
    );
    assert!(b.menu.get_ht_note().contains("unplug"), "{}", b.menu.get_ht_note());
    assert_eq!(b.menu.get_ht_access(), "USB access allowed: yes", "the status is read again");

    std::fs::write(sys.join("bus/usb/devices/1-1/idVendor"), "131d\n").unwrap();
    std::fs::write(sys.join("bus/usb/devices/1-1/idProduct"), "0158\n").unwrap();
    sgw::ht_box::redetect(&b.menu);
    assert_eq!(b.menu.get_ht_plugged(), "Head tracker plugged in: yes (infrared tracker, model 5, revision 2)");
    assert_eq!(b.menu.get_ht_summary(), "Missing: the firmware (press Get the firmware).");

    click(&b.menu, "Get the firmware");
    assert!(b.menu.get_fb_open());
    let row = b.menu.get_fb_data().rows.iter().position(|r| r.name == "dl").expect("dl listed");
    b.menu.invoke_fb_open_row(row as i32);
    let rows: Vec<String> = b.menu.get_fb_data().rows.iter().map(|r| r.name.to_string()).collect();
    b.menu.invoke_fb_select(rows.iter().position(|n| n == "setup.exe").expect("setup.exe listed") as i32);
    b.menu.invoke_fb_choose();
    assert!(!b.menu.get_fb_open());
    let note = b.menu.get_ht_note().to_string();
    assert!(note.starts_with("No firmware found in") && note.contains("not installed") && note.contains("install folder"), "{note}");

    click(&b.menu, "Get the firmware");
    assert!(b.menu.get_fb_open(), "the browser starts in the home folder again");
    let row = b.menu.get_fb_data().rows.iter().position(|r| r.name == "fwsrc").expect("fwsrc listed");
    b.pads.plug("/dev/pad1", "Pad One");
    b.ctl.pump();
    assert!(sgw::weekpad::WeekPad { menu: &b.menu }.dialog().is_some_and(|d| !d.points.is_empty()), "the file browser is a pad screen");
    b.menu.invoke_fb_open_row(row as i32);
    let rows: Vec<String> = b.menu.get_fb_data().rows.iter().map(|r| r.name.to_string()).collect();
    assert!(rows.contains(&"fake5.fw.gz".to_string()) && rows.contains(&"fake4.fw".to_string()), "{rows:?}");
    b.menu.invoke_fb_select(rows.iter().position(|n| n == "fake5.fw.gz").unwrap() as i32);
    b.menu.invoke_fb_choose();
    assert!(!b.menu.get_fb_open(), "chosen");
    assert_eq!(b.menu.get_ht_note(), "Copied 2 firmware files.");
    let fw = home.join(".config/linuxtrack/tir_firmware");
    assert!(fw.join("fake5.fw.gz").is_file() && fw.join("fake4.fw").is_file());
    assert_eq!(b.menu.get_ht_firmware(), "Firmware present: no", "model 5 revision 2 needs its own file");
    std::fs::write(fw.join("tir5v2.fw.gz"), "fake").unwrap();
    sgw::ht_box::redetect(&b.menu);
    assert_eq!(b.menu.get_ht_firmware(), "Firmware present: yes");
    assert_eq!(b.menu.get_ht_summary(), "Ready: the head tracker can be used.");

    std::fs::write(sys.join("bus/usb/devices/1-1/idProduct"), "01ff\n").unwrap();
    sgw::ht_box::redetect(&b.menu);
    assert!(b.menu.get_ht_summary().contains("is not supported"), "{}", b.menu.get_ht_summary());

    let labels: Vec<String> = sgw::weekpad::WeekPad { menu: &b.menu }.dialog().unwrap().points.into_iter().map(|p| p.label).collect();
    for l in ["AI analysis", "Head tracking", "Allow USB access", "Get the firmware", "Close"] {
        assert!(labels.iter().any(|x| x == l), "{l} missing from {labels:?}");
    }
    b.pads.press("/dev/pad1", "b");
    b.ctl.pump();
    assert!(!b.menu.get_gs_open(), "B closes Global settings");
    assert_eq!(b.menu.window().size(), before, "and back to the week's size");
    click(&b.menu, "Global settings");
    assert!(b.menu.get_gs_open());
    assert_eq!(b.menu.get_gs_tab(), 1, "it opens on the tab last shown");
    key(&b.menu, slint::platform::Key::LeftArrow);
    assert_eq!(b.menu.get_gs_tab(), 0);
    key(&b.menu, slint::platform::Key::RightArrow);
    assert_eq!(b.menu.get_gs_tab(), 1);
    key(&b.menu, slint::platform::Key::Escape);
    assert!(!b.menu.get_gs_open(), "Esc closes Global settings");
    click(&b.menu, "Global settings");
    click(&b.menu, "Close");
    assert!(!b.menu.get_gs_open());
    let mut opened = false;
    for n in 1..=6 {
        for _ in 0..n {
            key(&b.menu, slint::platform::Key::Tab);
        }
        text_key(&b.menu, " ");
        if b.menu.get_gs_open() {
            opened = true;
            break;
        }
        key(&b.menu, slint::platform::Key::Escape);
        b.menu.set_about_open(false);
        b.menu.set_choice_open(false);
        b.menu.invoke_help_closed();
    }
    assert!(opened, "Tab and Space open Global settings");
    for v in ["SGW_SYS_ROOT", "SGW_UDEV_RULES_DIR", "SGW_PKEXEC", "SGW_HEADTRACKER_DIR", "SGW_FW_UNPACKER", "SGW_FW_TMP"] {
        unsafe { std::env::remove_var(v) };
    }
}

fn the_analysis_model_switch(base: &PathBuf) {
    let home = base.join("analysis");
    let _ = std::fs::remove_dir_all(&home);
    let b = bed(&home, None);
    unsafe { std::env::remove_var("XDG_CONFIG_HOME") };
    let saved = || std::fs::read_to_string(home.join(".config/sgw/analysis.toml")).unwrap();
    assert!(!has(&b.menu, "Analysis: Online model"), "not on the week window itself");
    click(&b.menu, "Global settings");
    assert!(b.menu.get_gs_open());
    assert_eq!(b.menu.get_gs_tab(), 0, "AI analysis is the first tab");
    assert!(has(&b.menu, "Analysis: Online model") && has(&b.menu, "Analysis: Local model (this PC)"));
    assert_eq!(b.menu.get_gs_key_status(), "Online model: no key: put the key in ~/.config/sgw/online_api_key (one line). Until then, choose Local.");
    assert_eq!(b.menu.get_analysis_choice(), 0, "online by default");
    click(&b.menu, "Analysis: Local model (this PC)");
    assert_eq!(b.menu.get_analysis_choice(), 1);
    assert!(saved().contains("model = \"local\""), "{}", saved());
    click(&b.menu, "Analysis: Local model (this PC)");
    assert_eq!(b.menu.get_analysis_choice(), 1, "the active button keeps its choice");
    assert!(saved().contains("model = \"local\""));
    click(&b.menu, "Analysis: None (no language model)");
    assert_eq!(b.menu.get_analysis_choice(), 2);
    assert!(saved().contains("model = \"none\""), "{}", saved());
    assert_eq!(iq_llm::Config::saved_backend(), iq_llm::Backend::None);
    click(&b.menu, "Analysis: Online model");
    assert_eq!(b.menu.get_analysis_choice(), 0);
    assert!(saved().contains("model = \"online\""));
    click(&b.menu, "Close");
    let secret = "fake-key-SECRET-0123456789";
    std::fs::write(home.join(".config/sgw/online_api_key"), format!("{secret}\n")).unwrap();
    click(&b.menu, "Global settings");
    let status = b.menu.get_gs_key_status().to_string();
    assert!(status.starts_with("Online model: a key is saved on this PC. It is not checked"), "{status}");
    assert!(!status.contains("found") && !status.contains("works"), "{status}");
    assert!(!status.contains(secret) && !status.contains("SECRET"));
    let shown: Vec<String> = ElementHandle::query_descendants(&ElementHandle::find_by_element_type_name(&b.menu, "GlobalSettingsBox").next().unwrap())
        .find_all()
        .iter()
        .filter_map(|e| e.accessible_label().map(|l| l.to_string()))
        .collect();
    assert!(!shown.iter().any(|l| l.contains("SECRET")), "{shown:?}");
    click(&b.menu, "Close");
    iq_llm::Config::save_backend(iq_llm::Backend::Local).unwrap();
    click(&b.menu, "Global settings");
    assert_eq!(b.menu.get_analysis_choice(), 1);
    click(&b.menu, "Close");
}

fn no_racing_picture_chooser(base: &PathBuf) {
    let home = base.join("racingpic");
    let file = home.join(".config/sgw/week_racing_picture");
    std::fs::create_dir_all(file.parent().unwrap()).unwrap();
    std::fs::write(&file, "an-old-key\n").unwrap();
    let b = bed(&home, None);
    click(&b.menu, "Global settings");
    let shown: Vec<String> = ElementHandle::query_descendants(&ElementHandle::find_by_element_type_name(&b.menu, "GlobalSettingsBox").next().unwrap())
        .find_all()
        .iter()
        .filter_map(|e| e.accessible_label().map(|l| l.to_string()))
        .collect();
    assert!(!shown.iter().any(|l| l.contains("Sim Racing picture")), "{shown:?}");
    click(&b.menu, "Close");
    assert_eq!(std::fs::read_to_string(&file).unwrap(), "an-old-key\n", "the old file is neither read back nor rewritten");
}

fn host_here(menu: &sgw::week::Menu) {
    assert!(menu.get_lobby_setup().choose, "Host or Join first");
    menu.invoke_lobby_setup_act("host".into(), -1, 0, "".into());
    let rows = menu.get_lobby_setup().rows;
    let net = (0..rows.row_count()).find(|&i| rows.row_data(i).unwrap().label == "Network").expect("Host's network row");
    menu.invoke_lobby_setup_act("remove".into(), net as i32, 0, "".into());
}
