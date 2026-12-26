// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use std::cell::RefCell;
use std::rc::Rc;
use std::time::Instant;

use iq_sgwplay::controls::Controls;
use iq_sgwplay::pads::SharedPads;
use iq_sgwplay::seats::Plan;
use kramnik_ui::{App, MainWindow, refresh};
use slint::{ComponentHandle, LogicalSize};

static SERIAL: std::sync::Mutex<()> = std::sync::Mutex::new(());

fn window(pads: &SharedPads) -> (MainWindow, Rc<RefCell<App>>) {
    let h = std::env::temp_dir().join(format!("kramnik_ui_prompt_home_{}", std::process::id()));
    std::fs::create_dir_all(&h).unwrap();
    unsafe { iq_common::test_support::isolate_home(&h) };
    i_slint_backend_testing::init_no_event_loop();
    let (win, st) = kramnik_ui::build();
    win.window().set_size(LogicalSize::new(1600.0, 960.0));
    win.show().unwrap();
    {
        let mut a = st.borrow_mut();
        a.set_data_dir(&h.join("data"));
        a.pad_source = Box::new(pads.clone());
        a.pump_pads(Instant::now());
    }
    refresh(&win, &st);
    (win, st)
}

fn press(pads: &SharedPads, win: &MainWindow, st: &Rc<RefCell<App>>, name: &str) {
    pads.press("p1", name);
    st.borrow_mut().pump_pads(Instant::now());
    kramnik_ui::padnav::run(win, st);
    refresh(win, st);
}

fn solo(device: &str) -> Plan {
    let json = format!(
        r#"{{"game":"kramnikchess","mode":"local","seats":[{{"index":0,"kind":"here","device":"{device}","screen":0,"name":""}},{{"index":1,"kind":"ai","device":"","screen":0,"name":""}}],"address":"","port":47810,"password":"","name":"","extra":[]}}"#
    );
    Plan::from_json(&json).unwrap()
}

fn pad_words(card: &str) -> Vec<&'static str> {
    ["Pad:", "On the pad", "R3", "LB + RB", "D-pad"].into_iter().filter(|w| card.contains(w)).collect()
}

#[test]
fn keyboard_chosen_with_a_pad_plugged_in_shows_no_pad_prompt() {
    let _g = SERIAL.lock().unwrap_or_else(|e| e.into_inner());
    let pads = SharedPads::new();
    pads.plug("p1", "Xbox Wireless Controller");
    let (win, st) = window(&pads);
    st.borrow_mut().apply_plan(&solo("keyboard"));
    refresh(&win, &st);
    assert_eq!(st.borrow().controls, Controls::Keyboard);
    let card = st.borrow().card_text();
    assert!(pad_words(&card).is_empty(), "pad words {:?} on a keyboard player's card:\n{card}", pad_words(&card));
    assert!(card.contains("Keyboard and mouse") && card.contains("F1  this card"), "{card}");
    for b in ["right", "up", "a", "start"] {
        press(&pads, &win, &st, b);
    }
    assert!(st.borrow().pad_rings.is_empty(), "no pad ring after the keyboard was chosen");
    assert_eq!(win.get_pad_key().as_str(), "");
    assert!(!win.get_palette_open(), "the pad's Start does not open the menu after the keyboard was chosen");
    assert!(st.borrow().game.history.is_empty(), "the pad played nothing");

    st.borrow_mut().choose_controls(Controls::Pad);
    refresh(&win, &st);
    let card = st.borrow().card_text();
    assert!(card.contains("Pad:") && card.contains("R3"), "{card}");
    press(&pads, &win, &st, "right");
    assert!(!st.borrow().pad_rings.is_empty(), "the pad's ring once the pad was chosen");
    press(&pads, &win, &st, "start");
    assert!(win.get_palette_open(), "the pad's Start opens the menu");
    press(&pads, &win, &st, "b");

    st.borrow_mut().choose_controls(Controls::Keyboard);
    kramnik_ui::padnav::run(&win, &st);
    refresh(&win, &st);
    assert!(st.borrow().pad_rings.is_empty());
    let s = st.borrow().collect_settings();
    assert_eq!(s.str("controls"), Some("keyboard"));
}

#[test]
fn a_pad_chosen_in_the_lobby_has_the_pad_words() {
    let _g = SERIAL.lock().unwrap_or_else(|e| e.into_inner());
    let pads = SharedPads::new();
    pads.plug("p1", "Xbox Wireless Controller");
    let (win, st) = window(&pads);
    st.borrow_mut().apply_plan(&solo("p1"));
    refresh(&win, &st);
    assert_eq!(st.borrow().controls, Controls::Pad);
    assert!(st.borrow().card_text().contains("R3  pick with the pad"));
    press(&pads, &win, &st, "right");
    assert!(win.get_pad_key().as_str().starts_with("Pad:"), "{}", win.get_pad_key());
    assert!(!st.borrow().pad_rings.is_empty());
}

#[test]
fn nothing_chosen_follows_the_device_last_touched() {
    let _g = SERIAL.lock().unwrap_or_else(|e| e.into_inner());
    let pads = SharedPads::new();
    pads.plug("p1", "Xbox Wireless Controller");
    let (win, st) = window(&pads);
    assert_eq!(st.borrow().controls, Controls::Auto);
    let card = st.borrow().card_text();
    assert!(pad_words(&card).is_empty(), "a pad plugged in, not touched: keyboard words only:\n{card}");
    press(&pads, &win, &st, "right");
    let card = st.borrow().card_text();
    assert!(card.contains("R3") && !card.contains("F1"), "the pad touched: the pad's words only:\n{card}");
    std::thread::sleep(iq_pad::hints::Follow::DEBOUNCE);
    let k: slint::SharedString = "x".into();
    win.window().dispatch_event(slint::platform::WindowEvent::KeyPressed { text: k.clone() });
    win.window().dispatch_event(slint::platform::WindowEvent::KeyReleased { text: k });
    let card = st.borrow().card_text();
    assert!(pad_words(&card).is_empty(), "a key: keyboard words only:\n{card}");
    pads.unplug("p1");
    st.borrow_mut().pump_pads(Instant::now());
    refresh(&win, &st);
    let card = st.borrow().card_text();
    assert!(pad_words(&card).is_empty(), "no pad: keyboard words only:\n{card}");
}
