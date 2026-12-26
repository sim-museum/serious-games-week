// SPDX-License-Identifier: MPL-2.0

use iq_pad::hints::terms;
use iq_pad::InputKind;

const KB: InputKind = InputKind::KeyboardMouse;
const PAD: InputKind = InputKind::Pad;

fn check(what: &str, texts: impl Fn(InputKind) -> Vec<String>) {
    for kind in [KB, PAD] {
        for t in texts(kind) {
            terms::assert_for(kind, what, &t);
        }
    }
}

#[test]
fn the_practice_cards_name_one_controller() {
    use crate::practice_card::{sections, Where, CARDS, PAGES};
    check("practice card", |kind| {
        let mut out = vec![];
        for c in CARDS {
            for page in 0..PAGES {
                for (_, lines) in sections(c, kind.has_keyboard(), page) {
                    out.extend(lines);
                }
                out.push(Where::Dialog.footer(page, kind));
                out.push(Where::Play.footer(page, kind));
            }
        }
        out
    });
}

#[test]
fn the_f_key_legend_and_the_card_line_name_one_controller() {
    check("corner legend and card line", |kind| {
        vec![crate::play_hud::corner_hint(kind), crate::card::card_note(kind, true), crate::card::card_note(kind, false)]
    });
    assert_eq!(crate::play_hud::corner_hint(KB), "Esc  ·  ?");
    assert_eq!(crate::play_hud::corner_hint(PAD), "Start");
}

#[test]
fn the_hud_hints_name_one_controller() {
    use crate::play_hud::*;
    check("HUD hints", |kind| {
        let mut out = vec![
            preview_note(true, kind),
            preview_note(false, kind),
            dialog_foot(kind),
            replay_note(true, kind),
            replay_note(false, kind),
            pull_menu_hint(kind, "A"),
            spirit_hint(kind, "A"),
            format!("({}: call UP!)", iq_pad::hints::hint(&up_call(false), kind)),
            format!("({}: call UP!)", iq_pad::hints::hint(&up_call(true), kind)),
            crate::ui::screens::demo_keys(kind),
            crate::headset::view_words("end", false, kind),
            crate::headset::view_words("end", true, kind),
        ];
        if kind == KB {
            let mut k = vu_sim::key_throw::KeyThrow::new();
            for key in [vu_sim::key_throw::keys::KP_4, vu_sim::key_throw::keys::KP_6, vu_sim::key_throw::keys::KP_2, vu_sim::key_throw::keys::KP_8, vu_sim::key_throw::keys::KP_5, vu_sim::key_throw::keys::KP_7, vu_sim::key_throw::keys::KP_ADD, vu_sim::key_throw::keys::KP_9, vu_sim::key_throw::keys::KP_SUBTRACT, vu_sim::key_throw::keys::KP_7, vu_sim::key_throw::keys::KP_9, vu_sim::key_throw::keys::KP_ADD] {
                k.option(key);
                out.push(keyboard_note(&k.note));
            }
        }
        let mut m = vu_sim::match_::Match::new(1, 0);
        m.human_team = 0;
        let (f, by) = (m.teams[0][0], m.teams[1][0]);
        let d = vu_sim::var::Dict::new();
        d.set("fouled", vu_sim::var::Var::P(f));
        d.set("by", vu_sim::var::Var::P(by));
        d.set("caller", 1);
        m.call = d.clone();
        out.push(m.call_prompt_with(call_keys(kind)));
        d.set("caller", 0);
        m.call = d;
        out.push(m.call_prompt_with(call_keys(kind)));
        out
    });
    assert_eq!(dialog_foot(PAD), "▲▼ choose   ◀▶ change   A: do it");
    assert_eq!(pull_menu_hint(KB, "A"), "arrows: choose     Space: pull");
}

#[test]
fn the_turns_prompt_names_the_one_up_next_s_controller() {
    use crate::turns::{TurnPlayer, Turns};
    let mut t = Turns::default();
    t.players = vec![TurnPlayer { src: "keys".into(), name: "Ann".into(), ..Default::default() }, TurnPlayer { src: "pad1".into(), name: "Bo".into(), ..Default::default() }];
    t.remote = true;
    t.between = 1.0;
    let ann = t.pass_hint(PAD);
    assert_eq!(ann, "Ann, your turn. To pass it: P", "her seat is the keyboard, whatever this window's");
    terms::assert_for(KB, "turns", &ann);
    t.cur = 1;
    let bo = t.pass_hint(KB);
    assert_eq!(bo, "Bo, your turn. To pass it: Y");
    terms::assert_for(PAD, "turns", &bo);
    t.players[1].src = "net1".into();
    assert!(t.pass_hint(KB).ends_with(": P") && t.pass_hint(PAD).ends_with(": Y"), "a joined seat: this window's controller");
}

#[test]
fn the_who_panel_and_the_pick_name_one_controller() {
    check("who panel and pick", |kind| {
        vec![crate::who::hide_hint(kind), crate::pick::pick_hint(kind, true), crate::pick::pick_hint(kind, false)]
    });
    assert_eq!(crate::who::hide_hint(PAD), "Let go of LB + RB to hide this");
}

#[test]
fn the_waiting_room_buttons_name_one_controller() {
    use crate::netplay::{NetRole, NetStatus};
    let st = NetStatus { role: Some(NetRole::Host), ..Default::default() };
    check("waiting room", |kind| {
        let mut r = crate::ui::room::new_room(&st);
        crate::ui::room::set_words(&mut r, kind);
        let v = r.view();
        vec![v.start_text, v.leave_text, v.task_hint, v.display_keys, r.words.ready.clone(), r.words.not_ready.clone(), r.words.leave.clone()]
    });
    let mut r = crate::ui::room::new_room(&st);
    crate::ui::room::set_words(&mut r, PAD);
    assert_eq!(r.view().start_text, "Start Game (A)");
    crate::ui::room::set_words(&mut r, KB);
    assert_eq!(r.view().start_text, "Start Game (Enter)");
}

#[test]
fn the_menu_footers_and_screens_name_one_controller() {
    use crate::ui::menu::{item_words, menu_foot};
    check("menus and screens", |kind| {
        let mut out: Vec<String> = ["main", "settings", "practice"].iter().map(|p| menu_foot(kind, p, "A", "B")).collect();
        out.push(item_words("Instant replay (R)", kind));
        out.push(item_words("Your defender: a window of its own (F4)", kind));
        out.push(crate::ui::screens::analysis_keys(kind));
        out.push(crate::ui::screens::analysis_drill_keys(kind));
        out.push(crate::ui::ai::hint(kind));
        out.push(crate::ui::room::task_hint(kind));
        out.push(crate::ui::calib::finish_hint(kind).to_string());
        out.push(crate::ui::record::replay_keys(kind));
        out.push(crate::ui::lobby::lobby_keys(kind).to_string());
        out.push(crate::ui::lobby::setup_keys(kind, true).to_string());
        out.push(crate::ui::lobby::setup_keys(kind, false).to_string());
        out
    });
    assert_eq!(menu_foot(KB, "main", "A", "B"), "arrows: move   Enter: choose   Esc: close");
    assert_eq!(menu_foot(PAD, "main", "A", "B"), "D-pad: move   A: choose   B / Start: close   R3: point at anything");
}

#[test]
fn the_calibration_prompt_names_one_controller() {
    let k = crate::ui::calib::intro(KB);
    assert!(terms::pad_in(k).iter().all(|w| *w == "gamepad"), "{k}");
    terms::assert_for(PAD, "calibration", crate::ui::calib::intro(PAD));
    let k = crate::ui::calib::intro_room(KB);
    assert!(terms::pad_in(k).iter().all(|w| *w == "gamepad"), "{k}");
    terms::assert_for(PAD, "room calibration", crate::ui::calib::intro_room(PAD));
}

#[test]
fn the_hints_follow_the_device_last_touched() {
    use crate::bindings::PadEvent;
    use crate::input::RawEv;
    let wait = || std::thread::sleep(iq_pad::hints::Follow::DEBOUNCE + std::time::Duration::from_millis(40));
    let mut h = crate::input::Human::new(crate::args::init(true));
    h.keyboard = true;
    h.auto_device = false;
    let key = RawEv::Key { code: 32, pressed: true, echo: false, ctrl: false, shift: false, alt: false };
    let btn = RawEv::Pad(PadEvent::Button { device: 0, index: 0, pressed: true });
    h.note_device(&key);
    assert_eq!(h.hint_kind(), KB);
    h.note_device(&btn);
    assert_eq!(h.hint_kind(), PAD, "the pad touched: its hints");
    h.note_device(&key);
    assert_eq!(h.hint_kind(), PAD, "not back again within the debounce");
    wait();
    assert_eq!(h.hint_kind(), KB, "the key pressed last: the keyboard's, once the debounce is over");
    h.keyboard = false;
    h.note_device(&key);
    wait();
    assert_eq!(h.hint_kind(), PAD, "a pad chosen: the pad's hints");
    assert_eq!(h.seat_kind(1, true), PAD);
    assert_eq!(h.seat_kind(0, true), PAD, "two here: the first keeps her chosen pad");
}

#[test]
fn the_controls_card_names_one_controller() {
    for t in crate::command_sheet::card_texts(true, false, true) {
        terms::assert_for(KB, "keyboard controls card", &t);
    }
    for simple in [false, true] {
        for t in crate::command_sheet::card_texts(false, simple, true) {
            terms::assert_for(PAD, "pad controls card", &t);
        }
    }
    assert!(crate::command_sheet::sheet_title(false, false, true).contains("COMPARED"));
}

#[test]
#[ignore]
fn dump_hint_texts() {
    use crate::play_hud::*;
    let Ok(dir) = std::env::var("VU_HINT_DUMP") else { return };
    let card = crate::practice_card::card_for("swings").unwrap();
    for (kind, name) in [(KB, "keyboard"), (PAD, "pad")] {
        let mut practice = vec![format!("[{}: the practice card beside the dialog, page 1 and 2]", card.title)];
        for page in 0..crate::practice_card::PAGES {
            for (head, lines) in crate::practice_card::sections(card, kind.has_keyboard(), page) {
                practice.push(format!("{head}:"));
                practice.extend(lines.into_iter().map(|l| format!("  {l}")));
            }
            practice.push(crate::practice_card::Where::Dialog.footer(page, kind));
        }
        practice.push("[the practice dialog's foot]".into());
        practice.push(dialog_foot(kind));
        practice.push("[in play: the card's foot]".into());
        practice.push(crate::practice_card::Where::Play.footer(0, kind));
        let hud = vec![
            format!("corner: {}", corner_hint(kind)),
            format!("card line: {}", crate::card::card_note(kind, true)),
            format!("preview: {}", preview_note(false, kind)),
            format!("replay: {}", replay_note(true, kind)),
            format!("pull menu: {}", pull_menu_hint(kind, "A")),
            format!("spirit: {}", spirit_hint(kind, "A")),
            format!("demo: {}", crate::ui::screens::demo_keys(kind)),
            format!("who: {}", crate::who::hide_hint(kind)),
            format!("pick: {}", crate::pick::pick_hint(kind, true)),
            format!("menu: {}", crate::ui::menu::menu_foot(kind, "main", "A", "B")),
            format!("settings: {}", crate::ui::menu::menu_foot(kind, "settings", "A", "B")),
            format!("calibration: {}", crate::ui::calib::intro(kind)),
            format!("replay bar: {}", crate::ui::record::replay_keys(kind)),
        ];
        std::fs::write(format!("{dir}/ult_practice_{name}.txt"), practice.join("\n") + "\n").unwrap();
        std::fs::write(format!("{dir}/ult_hud_{name}.txt"), hud.join("\n") + "\n").unwrap();
    }
}

fn practice_start_texts(h: &mut crate::input::Human, practice: &str) -> Vec<String> {
    let dir = std::env::temp_dir().join(format!("vu_hints_start_{}_{}", std::process::id(), practice));
    std::fs::create_dir_all(&dir).unwrap();
    let mut ui = crate::ui::Ui::new(dir);
    ui.size = bevy::prelude::Vec2::new(1600.0, 900.0);
    let (mut sim, mut cam) = (crate::sim::build_sim(1), crate::camera::CameraRig::default());
    let mut c = crate::ui::Ctx { h, sim: &mut sim, cam: &mut cam };
    c.sim.m.pr_hold = true;
    crate::ui::menu::choose(&mut ui, &mut c, practice);
    ui.dialog_tick(&mut c);
    assert!(ui.dialog_up, "{practice}: the practice dialog is up");
    let mut seen: Vec<String> = vec![];
    if let Some(cv) = ui.draw(&mut c) {
        seen.extend(crate::ui::room::row_texts(&cv));
    }
    for dialog in [true, false] {
        let mut hud = crate::play_hud::PlayHud::default();
        let keys = bevy::prelude::ButtonInput::<bevy::prelude::KeyCode>::default();
        crate::play_hud::feed_pads(&mut hud, c.h, &mut c.sim.m, &keys);
        hud.ui_dialog = dialog;
        if !dialog {
            c.sim.m.pr_hold = false;
            c.sim.m.pr_wait_start = false;
        }
        let mut cv = crate::canvas::Canvas::for_test();
        hud.draw_for_test(&mut cv, &mut c.sim.m);
        seen.extend(cv.texts());
    }
    if practice == "p_swings" {
        assert!(seen.iter().any(|t| t == "Swings"), "the card is up beside the dialog: {seen:?}");
    }
    seen
}

fn assert_texts(kind: InputKind, what: &str, seen: &[String]) {
    for t in seen {
        terms::assert_for(kind, what, &t.replace("number pad", "keypad"));
    }
}

fn test_human(keyboard: bool) -> crate::input::Human {
    let mut h = crate::input::Human::new(crate::args::init(true));
    h.devices.push(crate::input::Dev { id: 0, name: "Xbox 360 Controller".into(), raw: Default::default(), entity: None });
    h.persist = false;
    h.auto_device = true;
    h.keyboard = keyboard;
    h.s.keyboard = keyboard;
    h
}

const KEY_SPACE: crate::input::RawEv = crate::input::RawEv::Key { code: 32, pressed: true, echo: false, ctrl: false, shift: false, alt: false };
const PAD_A: crate::input::RawEv = crate::input::RawEv::Pad(crate::bindings::PadEvent::Button { device: 0, index: 0, pressed: true });

#[test]
fn the_practice_start_names_the_players_own_controller() {
    for (case, keyboard, last, want) in [("pad", false, &PAD_A, PAD), ("keyboard set, the pad pressed", true, &PAD_A, PAD), ("keyboard", true, &KEY_SPACE, KB)] {
        for practice in ["p_swings", "p_throw", "p_defence_drill", "p_cup_def"] {
            let mut h = test_human(keyboard);
            h.note_device(last);
            assert_eq!(h.hint_kind(), want, "{case}");
            let seen = practice_start_texts(&mut h, practice);
            assert_texts(want, &format!("{practice} start, {case}"), &seen);
        }
    }
}

#[test]
fn one_human_s_setting_follows_the_device_in_use() {
    use crate::bindings::PadEvent;
    use crate::input::RawEv;
    let mut h = test_human(true);
    assert!(h.setting_follows(), "one human, no lobby row: the setting follows");
    h.note_device(&PAD_A);
    assert!(!h.keyboard && !h.s.keyboard && h.s.device == "Xbox 360 Controller", "the setting is the gamepad's now");
    assert_eq!(h.controls_notice.take().as_deref(), Some("Controller: gamepad"));
    assert_eq!(h.hint_kind(), PAD);
    assert_texts(PAD, "practice start after the switch", &practice_start_texts(&mut h, "p_swings"));
    h.note_device(&KEY_SPACE);
    assert!(h.keyboard && h.s.keyboard, "a key: the keyboard again");
    assert_eq!(h.controls_notice.take().as_deref(), Some("Controller: keyboard and mouse"));
    assert_eq!(h.hint_kind(), KB);
    assert_texts(KB, "practice start after the switch back", &practice_start_texts(&mut h, "p_swings"));
    let stick = |v: f64| RawEv::Pad(PadEvent::Motion { device: 0, axis: 0, value: v });
    h.note_device(&stick(0.4));
    h.note_device(&stick(0.8));
    assert!(h.keyboard && h.controls_notice.is_none(), "a stick just pushed: not yet");
    std::thread::sleep(iq_pad::hints::Follow::DEBOUNCE + std::time::Duration::from_millis(40));
    h.note_device(&stick(0.8));
    assert!(!h.keyboard, "the stick held: the gamepad");
    h.controls_notice = None;
    h.note_device(&RawEv::Key { code: 61, pressed: true, echo: false, ctrl: true, shift: false, alt: false });
    assert!(!h.keyboard && h.controls_notice.is_none());
}

#[test]
fn a_click_in_the_waiting_room_never_changes_the_controller() {
    use crate::input::RawEv;
    let mut h = test_human(false);
    assert!(h.setting_follows() && !h.keyboard);
    let click = RawEv::MouseButton { right: false, pressed: true, ground: None };
    h.menu_up = true;
    h.note_device(&click);
    assert!(!h.keyboard && !h.s.keyboard && h.controls_notice.is_none(), "a click in the room: still the gamepad");
    h.menu_up = false;
    h.note_device(&click);
    assert!(h.keyboard, "a click in play: one human's setting follows the mouse (as before)");
}

#[test]
fn a_row_s_choice_is_strict() {
    use iq_sgwplay::seats::{Plan, Seat};
    for (device, keyboard) in [("keyboard", true), ("gilrs:0", false)] {
        let mut h = test_human(!keyboard);
        let mut plan = Plan::new("ultimate", "local", vec![Seat::with(0, "here", device, 0), Seat::new(1)]);
        plan.seats[0].name = "Ann".into();
        h.apply_here_plan(&plan);
        h.keyboard = keyboard;
        assert!(!h.setting_follows(), "{device}: a row's choice");
        let other = if keyboard { PAD_A } else { KEY_SPACE };
        h.note_device(&other);
        assert_eq!(h.keyboard, keyboard, "{device}: the setting stays the row's");
        assert!(h.controls_notice.is_none());
        assert!(h.strict_ignores(&other), "{device}: the other device does not play for her");
        assert!(!h.strict_ignores(if keyboard { &KEY_SPACE } else { &PAD_A }), "{device}: her own does");
        if keyboard {
            assert!(h.keys_on(), "the keyboard row: a pad press does not take the keys away");
        }
        assert_eq!(h.hint_kind(), if keyboard { KB } else { PAD });
        h.menu_up = true;
        assert!(!h.strict_ignores(&other), "{device}: the menus take any device");
    }
}

#[test]
fn the_new_actions_name_one_controller() {
    use crate::variety::{entries_for, panel_text, Variety, FAKES, KEY_ONLY};
    check("variety throw challenge", |kind| {
        let kb = kind.has_keyboard();
        let mut out = vec![];
        let list = entries_for(kb);
        for simple in [false, true] {
            let simple = simple && !kb;
            for e in &list {
                out.push(e.command(kb, simple).to_string());
            }
            let mut v = Variety::default();
            (v.on, v.keyboard, v.simple_pad) = (true, kb, simple);
            out.extend(panel_text(&v, &[], kb, simple));
            for e in list.iter().take(12).chain(list.iter().rev().take(16)) {
                out.extend(panel_text(&v, std::slice::from_ref(&e.id), kb, simple));
            }
        }
        out
    });
    for (id, _, pad, simple, keys) in FAKES {
        terms::assert_for(PAD, id, pad);
        terms::assert_for(PAD, id, simple);
        terms::assert_for(KB, id, keys);
    }
    for (id, name, keys) in KEY_ONLY {
        terms::assert_for(KB, id, name);
        terms::assert_for(KB, id, keys);
    }
    for set in [crate::command_set::CommandSet::Thrower, crate::command_set::CommandSet::Receiver, crate::command_set::CommandSet::Mark, crate::command_set::CommandSet::Defender] {
        for (name, pad, keys) in crate::command_set::rows(set) {
            for kind in [KB, PAD] {
                terms::assert_for(kind, "command set row", name);
            }
            if !pad.is_empty() {
                terms::assert_for(PAD, "command set pad", pad);
            }
            if !keys.is_empty() {
                terms::assert_for(KB, "command set keys", keys);
            }
        }
    }
    check("settings values", |kind| {
        vec![
            crate::ui::menu::auto_def_words(true, kind),
            crate::ui::menu::auto_def_words(false, kind),
            crate::ui::lobby::setup_keys(kind, true).to_string(),
            crate::ui::lobby::setup_keys(kind, false).to_string(),
        ]
    });
    check("head tracking", |kind| {
        use crate::tracker::Source;
        let mut out = vec![crate::ui::headpage::source_words("off", None, kind)];
        for src in [Source::Webcam, Source::IrTracker, Source::Program] {
            out.push(crate::ui::headpage::status_words(src, false, false, kind));
            out.push(crate::ui::headpage::status_words(src, true, false, kind));
        }
        for (on_o, thrower, stick) in [(false, false, false), (true, true, false), (true, true, true), (true, false, false)] {
            for win in [false, true] {
                out.push(crate::play_hud::head_hint(false, kind.has_keyboard(), on_o, thrower, stick, win).to_lowercase());
            }
        }
        for win in [false, true] {
            for c in [crate::pad::camera_ctl(win), crate::pad::look_switch_ctl(win), crate::pad::recentre_ctl(win)] {
                out.push(iq_pad::hints::hint(&c, kind).to_string());
            }
        }
        out
    });
}

#[test]
fn two_players_here_the_first_on_the_keyboard_keeps_her_keys() {
    let mut h = test_human(true);
    h.auto_device = false;
    h.players_wanted = 2;
    h.note_device(&KEY_SPACE);
    h.note_device(&PAD_A);
    assert_eq!(h.hint_kind(), PAD, "the shared screens: the pad touched last");
    assert_eq!(h.seat_kind(0, true), KB, "the first player's own: her keyboard");
    let mut m = vu_sim::match_::Match::new(1, 0);
    m.human_team = 0;
    m.human_team2 = 1;
    h.pad.aiming = true;
    h.pad.aim_set = false;
    let t = crate::play_hud::throw_text(&h, &mut m, &h.pad);
    assert!(t.contains("mouse"), "{t}");
    terms::assert_for(KB, "first player's no-target line", &t);
}
