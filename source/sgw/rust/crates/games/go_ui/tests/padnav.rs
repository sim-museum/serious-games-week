// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use std::cell::RefCell;
use std::path::PathBuf;
use std::rc::Rc;
use std::time::Instant;

use go_ui::forms::FormId;
use go_ui::{App, MainWindow, refresh};
use iq_sgwplay::pads::SharedPads;
use slint::platform::{Key, WindowEvent};
use slint::{ComponentHandle, LogicalSize, Model};

static SERIAL: std::sync::Mutex<()> = std::sync::Mutex::new(());

fn scratch(tag: &str) -> PathBuf {
    let base = std::env::var_os("TEST_SCRATCH").map_or_else(|| PathBuf::from(env!("CARGO_TARGET_TMPDIR")), PathBuf::from);
    let d = base.join(format!("go_padnav_{tag}_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).unwrap();
    d
}

struct Rig {
    win: MainWindow,
    st: Rc<RefCell<App>>,
    pads: SharedPads,
}

impl Rig {
    fn new(tag: &str) -> Rig {
        let home = scratch(tag);
        unsafe {
            iq_common::test_support::isolate_home(&home);
            std::env::set_var("XDG_CONFIG_HOME", home.join(".config"));
            std::env::set_var("SGW_SCREENS", "1");
            std::env::set_var("SGW_OFF", "1");
            std::env::set_var("IQ_LLM_KEEP_WARM", "0");
        }
        i_slint_backend_testing::init_no_event_loop();
        let (win, st) = go_ui::build();
        win.window().set_size(LogicalSize::new(1600.0, 960.0));
        win.show().unwrap();
        win.invoke_focus_host();
        let pads = SharedPads::new();
        pads.plug("p1", "Pad one");
        {
            let mut a = st.borrow_mut();
            a.engine_allowed = false;
            a.cfg.path = None;
            a.sgf_dir = Some(home.display().to_string());
            a.pad_source = Box::new(pads.clone());
        }
        Rig { win, st, pads }
    }
    fn pad(&self, name: &str) {
        self.pads.press("p1", name);
        self.st.borrow_mut().pump_pads(Instant::now());
        go_ui::padnav::run(&self.win, &self.st);
        refresh(&self.win, &self.st);
    }
    fn key(&self, k: Key) {
        let t: slint::SharedString = String::from(char::from(k)).into();
        self.win.window().dispatch_event(WindowEvent::KeyPressed { text: t.clone() });
        self.win.window().dispatch_event(WindowEvent::KeyReleased { text: t });
    }
    fn menu_to(&self, id: usize) {
        for _ in 0..80 {
            let sel = self.win.get_menu_sel();
            if sel >= 0 && self.win.get_menu().row_data(sel as usize).is_some_and(|e| e.id as usize == id) {
                return;
            }
            self.pad("down");
        }
        panic!("the pad never reached menu entry {id}");
    }
}

#[test]
fn start_opens_the_game_menu_and_a_pad_uses_an_entry() {
    let _g = SERIAL.lock().unwrap_or_else(|e| e.into_inner());
    let r = Rig::new("menu");
    assert!(!r.win.get_menu_open());
    r.pad("start");
    assert!(r.win.get_menu_open(), "Start opens the game menu");
    assert!(r.win.get_menu_sel() >= 0, "the pad points at an entry");
    let first = r.win.get_menu_sel();
    r.pad("down");
    assert!(r.win.get_menu_sel() > first, "D-pad down moves the row");
    r.pad("up");
    assert_eq!(r.win.get_menu_sel(), first);
    r.pad("b");
    assert!(!r.win.get_menu_open(), "B closes the menu");
    r.pad("start");
    r.menu_to(go_ui::C_ABOUT);
    r.pad("a");
    assert!(!r.win.get_menu_open(), "A used the entry");
    assert_eq!(r.win.get_dialog(), 4, "About is open");
    r.pad("a");
    assert_eq!(r.win.get_dialog(), 0, "A closes About");
    r.pad("start");
    r.menu_to(go_ui::C_ABOUT);
    r.pad("a");
    r.pad("b");
    assert_eq!(r.win.get_dialog(), 0, "B closes About");
}

#[test]
fn the_file_browser_picks_a_file_by_pad() {
    let _g = SERIAL.lock().unwrap_or_else(|e| e.into_inner());
    let r = Rig::new("fb");
    let dir = PathBuf::from(r.st.borrow().sgf_dir.clone().unwrap());
    let sample = concat!(env!("CARGO_MANIFEST_DIR"), "/../../../tools/go_ui/shots/tree_game.sgf");
    std::fs::copy(sample, dir.join("tree_game.sgf")).unwrap();
    let want_nodes = go::sgf::parse_sgf_bytes(&std::fs::read(sample).unwrap()).unwrap().nodes_in_tree().len();
    r.pad("start");
    r.menu_to(go_ui::C_LOAD);
    r.pad("a");
    assert!(r.win.get_fb_open(), "the pad opened the file browser");
    assert_eq!(r.win.get_fb_data().title.as_str(), "Load SGF");
    r.pad("down");
    r.pad("a");
    assert!(!r.win.get_fb_open(), "A chose the file");
    assert_eq!(r.st.borrow().game.tree.nodes_in_tree().len(), want_nodes, "the game was loaded");
    r.pad("start");
    r.menu_to(go_ui::C_LOAD);
    r.pad("a");
    assert!(r.win.get_fb_open());
    r.pad("b");
    assert!(!r.win.get_fb_open(), "B closes the browser");
    assert_eq!(r.win.get_dialog(), 0);
}

#[test]
fn forms_by_pad() {
    let _g = SERIAL.lock().unwrap_or_else(|e| e.into_inner());
    let r = Rig::new("forms");
    r.st.borrow_mut().open_form(FormId::Ai);
    refresh(&r.win, &r.st);
    assert!(!r.win.get_form_title().is_empty());
    assert_eq!(r.win.get_form_sel(), -1, "no highlight without a pad");
    r.pad("down");
    refresh(&r.win, &r.st);
    let sel = r.win.get_form_sel();
    assert!(sel >= 0, "the pad points at a row");
    let (kind, before) = {
        let a = r.st.borrow();
        let row = &a.form.as_ref().unwrap().rows[sel as usize];
        (row.kind, row.text.clone())
    };
    assert!(matches!(kind, 3 | 4 | 8 | 9));
    if kind == 3 {
        r.pad("right");
        let after = r.st.borrow().form.as_ref().unwrap().rows[sel as usize].text.clone();
        assert_ne!(before, after, "right changes the choice");
    }
    r.pad("b");
    assert!(r.win.get_form_title().is_empty(), "B closes the form");
    r.st.borrow_mut().open_form(FormId::Network);
    refresh(&r.win, &r.st);
    assert!(!r.win.get_form_title().is_empty());
    r.pad("start");
    assert!(r.win.get_form_title().is_empty(), "Start closes it");
    r.st.borrow_mut().open_form(FormId::Players);
    refresh(&r.win, &r.st);
    r.pad("b");
    assert!(r.win.get_form_title().is_empty());
}

#[test]
fn esc_closes_the_top_dialog_before_it_opens_the_menu() {
    let _g = SERIAL.lock().unwrap_or_else(|e| e.into_inner());
    let r = Rig::new("esc");
    r.st.borrow_mut().open_form(FormId::Network);
    refresh(&r.win, &r.st);
    r.key(Key::Escape);
    assert!(r.win.get_form_title().is_empty() && !r.win.get_menu_open(), "Esc closed the form only");
    r.win.invoke_menu_activated(go_ui::C_ABOUT as i32);
    assert_eq!(r.win.get_dialog(), 4);
    r.key(Key::Escape);
    assert!(r.win.get_dialog() == 0 && !r.win.get_menu_open(), "Esc closed About only");
    r.st.borrow_mut().open_form(FormId::Network);
    refresh(&r.win, &r.st);
    r.key(Key::F1);
    assert!(r.win.get_card_open(), "F1 shows the card over a dialog");
    r.key(Key::Escape);
    assert!(!r.win.get_card_open() && !r.win.get_form_title().is_empty(), "the card closed first");
    r.key(Key::Escape);
    assert!(r.win.get_form_title().is_empty() && !r.win.get_menu_open(), "then the form");
    r.st.borrow_mut().open_lobby(Some("local"));
    refresh(&r.win, &r.st);
    assert!(r.win.get_lobby_open());
    r.key(Key::Escape);
    assert!(!r.win.get_lobby_open() && !r.win.get_menu_open(), "Esc closed the lobby only");
    r.win.invoke_menu_activated(go_ui::C_LOAD as i32);
    assert!(r.win.get_fb_open());
    r.key(Key::Escape);
    assert!(!r.win.get_fb_open() && !r.win.get_menu_open(), "Esc closed the browser only");
    r.key(Key::Escape);
    assert!(r.win.get_menu_open());
}

#[test]
fn the_card_and_who_is_playing_by_pad() {
    let _g = SERIAL.lock().unwrap_or_else(|e| e.into_inner());
    let r = Rig::new("common");
    r.st.borrow_mut().pump_pads(std::time::Instant::now());
    r.key(Key::F1);
    let card = r.win.get_card_text().to_string();
    for needle in ["F1", "Tab (hold)", "Esc", "Enter", "Ctrl+K", "Numpad 1-9"] {
        assert!(card.contains(needle), "{needle} on the card: {card}");
    }
    iq_pad::hints::terms::assert_for(iq_pad::InputKind::KeyboardMouse, "the keys' card", &card);
    r.key(Key::F1);
    assert!(!r.win.get_card_open());
    r.pad("back");
    std::thread::sleep(iq_pad::buttons::CHORD_WINDOW + std::time::Duration::from_millis(30));
    go_ui::padnav::run(&r.win, &r.st);
    refresh(&r.win, &r.st);
    assert!(r.win.get_card_open(), "Back shows the card (after a moment, in case A follows)");
    let card = r.win.get_card_text().to_string();
    for needle in ["Start", "Back", "LB + RB", "D-pad", "X  pass"] {
        assert!(card.contains(needle), "{needle} on the pad's card: {card}");
    }
    assert!(!card.contains("Ctrl+K") && !card.contains("F1"), "{card}");
    r.pad("b");
    assert!(!r.win.get_card_open(), "B hides it");
    r.pads.press("p1", "lb");
    r.pads.press("p1", "rb");
    r.st.borrow_mut().pump_pads(Instant::now());
    go_ui::padnav::run(&r.win, &r.st);
    refresh(&r.win, &r.st);
    assert!(r.win.get_who_open(), "LB + RB shows who is playing");
    assert!(r.win.get_who_text().contains("Black"));
    r.st.borrow_mut().who_until = Some(Instant::now() - std::time::Duration::from_secs(1));
    go_ui::padnav::run(&r.win, &r.st);
    refresh(&r.win, &r.st);
    assert!(!r.win.get_who_open(), "and it goes away");
}

fn last_move(r: &Rig) -> Option<(i32, i32)> {
    let a = r.st.borrow();
    a.game.tree.single_move(a.game.current).ok().flatten().and_then(|m| m.coords)
}

fn depth(r: &Rig) -> i64 {
    let a = r.st.borrow();
    a.game.tree.depth(a.game.current).unwrap() as i64
}

fn rings(r: &Rig) -> Vec<(i32, f32, f32)> {
    let m = r.win.get_pad_rings();
    (0..m.row_count()).map(|i| { let g = m.row_data(i).unwrap(); (g.kind, g.x, g.y) }).collect()
}

fn walk(from: u8, to: u8) -> Vec<&'static str> {
    let (fc, fr) = iq_common::zoom::cell_of_digit(from).unwrap();
    let (tc, tr) = iq_common::zoom::cell_of_digit(to).unwrap();
    let mut v = vec![];
    for _ in fc..tc { v.push("right"); }
    for _ in tc..fc { v.push("left"); }
    for _ in fr..tr { v.push("down"); }
    for _ in tr..fr { v.push("up"); }
    v
}

fn focus_id(r: &Rig) -> Option<String> {
    r.st.borrow().pads.iter().find(|(p, _)| p == "p1").and_then(|(_, d)| d.focus.id.clone())
}

#[test]
fn the_d_pad_frames_a_point_and_a_plays_there() {
    let _g = SERIAL.lock().unwrap_or_else(|e| e.into_inner());
    let r = Rig::new("board");
    let (bx, by) = r.st.borrow().game.board_size().unwrap();
    let (cx, cy) = (bx / 2, by / 2);
    r.pad("right");
    assert_eq!(focus_id(&r), Some(format!("p{}_{}", cx + 1, cy)), "the d-pad moved the frame");
    let on_show = rings(&r);
    assert_eq!(on_show.len(), 1, "the seat's ring is on show");
    assert_eq!(on_show[0].0, 0, "a focus ring");
    r.pad("up");
    r.pad("a");
    assert_eq!(last_move(&r), Some((cx + 1, cy + 1)), "A played where the ring was");
    r.pad("x");
    assert_eq!(depth(&r), 2);
    assert_eq!(last_move(&r), None, "X passed for White");
    r.pad("y");
    assert_eq!(depth(&r), 2);
}

#[test]
fn a_form_stays_modal_and_start_is_its_ok() {
    let _g = SERIAL.lock().unwrap_or_else(|e| e.into_inner());
    let r = Rig::new("modal");
    r.pad("right");
    let framed = focus_id(&r);
    r.st.borrow_mut().open_form(FormId::Network);
    refresh(&r.win, &r.st);
    assert!(!r.win.get_form_title().is_empty());
    r.pad("left");
    r.pad("up");
    assert_eq!(depth(&r), 0, "nothing was played on the board");
    r.pad("start");
    assert!(r.win.get_form_title().is_empty(), "Start is the form's OK / Close");
    assert_eq!(focus_id(&r), framed, "the board's ring stayed where it was");
}

use go::sgf::Colour;
use go_ui::together_ui::PadSide;

fn make_p1_a_guest(r: &Rig) {
    r.pads.plug("p0", "Pad zero");
    r.st.borrow_mut().together.drivers = vec![("p0".into(), Some(PadSide::Side(Colour::B))), ("p1".into(), Some(PadSide::Side(Colour::W)))];
}

fn menu_labels(r: &Rig) -> Vec<String> {
    let m = r.win.get_menu();
    (0..m.row_count()).filter_map(|i| m.row_data(i)).filter(|e| !e.separator).map(|e| e.text.to_string()).collect()
}

fn point_ids(r: &Rig, guest: bool) -> Vec<String> {
    let a = r.st.borrow();
    let mut v: Vec<String> = go_ui::padlayer::board_points(&r.win, &a).into_iter().map(|p| p.id).collect();
    v.extend(go_ui::padlayer::command_points(&r.win, guest).into_iter().map(|p| p.id));
    v
}

fn until_framed(r: &Rig, name: &str, want: &str, max: usize) -> bool {
    for _ in 0..max {
        if focus_id(r).as_deref() == Some(want) {
            return true;
        }
        r.pad(name);
    }
    focus_id(r).as_deref() == Some(want)
}

#[test]
fn a_guests_start_opens_the_seat_menu_with_no_host_command() {
    let _g = SERIAL.lock().unwrap_or_else(|e| e.into_inner());
    let r = Rig::new("seat");
    make_p1_a_guest(&r);
    r.pad("start");
    assert!(r.win.get_menu_open(), "Start opens a menu");
    let labels = menu_labels(&r);
    assert!(labels.iter().any(|l| l == "Resign") && labels.iter().any(|l| l == "Pass") && labels.iter().any(|l| l == "Leave this game") && labels.iter().any(|l| l == "Controls card"), "{labels:?}");
    for bad in ["New Game", "Load", "Save", "Quit", "Reset", "Player", "Clock", "Settings", "Network", "who is playing", "AI", "Learn", "Teaching", "Analy"] {
        assert!(!labels.iter().any(|l| l.contains(bad)), "the seat menu holds {bad}: {labels:?}");
    }
    r.pad("b");
    assert!(!r.win.get_menu_open());
    assert!(menu_labels(&r).iter().any(|l| l.contains("New Game")), "the full menu is back once the drawer closed");
}

#[test]
fn a_guests_d_pad_reaches_resign_and_a_does_what_the_button_does() {
    let _g = SERIAL.lock().unwrap_or_else(|e| e.into_inner());
    let r = Rig::new("guest_resign");
    make_p1_a_guest(&r);
    let ids = point_ids(&r, true);
    assert!(ids.iter().any(|i| i == "resign") && ids.iter().any(|i| i == "pass"), "{ids:?}");
    assert!(!ids.iter().any(|i| i.starts_with("aid") || i.starts_with("tab")), "the analysis controls are the host's");
    assert!(until_framed(&r, "right", "resign", 60), "the d-pad reached Resign: at {:?}", focus_id(&r));
    r.pad("a");
    assert!(r.st.borrow().status.contains("resigns"), "A on Resign resigned, as the button does: {:?}", r.st.borrow().status);
}

#[test]
fn the_hosts_start_still_opens_the_full_menu() {
    let _g = SERIAL.lock().unwrap_or_else(|e| e.into_inner());
    let r = Rig::new("host_menu");
    r.pad("start");
    let labels = menu_labels(&r);
    assert!(labels.iter().any(|l| l.contains("New Game")) && labels.iter().any(|l| l.contains("Save")), "{labels:?}");
    assert!(labels.len() > 30, "the full menu: {} entries", labels.len());
    r.pad("b");
    let ids = point_ids(&r, false);
    assert!(ids.iter().any(|i| i == "resign") && ids.iter().any(|i| i.starts_with("aid")), "the host has the analysis controls too: {ids:?}");
    let graph = r.win.get_analysis_shown() && r.win.get_analysis_note().is_empty();
    assert_eq!(ids.iter().any(|i| i.starts_with("tab")), graph, "{ids:?}");
}

#[test]
fn a_guests_leave_gives_up_only_its_own_seat() {
    let _g = SERIAL.lock().unwrap_or_else(|e| e.into_inner());
    let r = Rig::new("leave");
    make_p1_a_guest(&r);
    r.pad("start");
    r.menu_to(go_ui::C_LEAVE);
    r.pad("a");
    let a = r.st.borrow();
    assert_eq!(a.together.drivers.len(), 1, "the guest's seat is gone");
    assert_eq!(a.together.drivers[0].0, "p0", "and the host's stays");
}

fn ring_on_box(r: &Rig, c: &str) -> (i32, i32) {
    use slint::Model;
    let m = r.win.get_pad_rings();
    assert_eq!(m.row_count(), 1, "one ring, on the box ({c}); none on the board behind");
    let ring = m.row_data(0).unwrap();
    let d = iq_ui::dialogpad::dialog_under(&r.win, "x", c).unwrap_or_else(|| panic!("{c} is not on show"));
    assert!(d.points.iter().any(|p| (p.rect.x, p.rect.y) == (ring.x as i32, ring.y as i32)), "the ring is on one of {c}'s controls");
    (ring.x as i32, ring.y as i32)
}

fn press_labelled(r: &Rig, c: &str, label: &str) {
    for _ in 0..16 {
        let d = iq_ui::dialogpad::dialog_under(&r.win, "x", c).unwrap();
        let on = d.points.iter().find(|p| p.label == label).unwrap_or_else(|| panic!("no {label} in {c}"));
        let m = r.win.get_pad_rings();
        if slint::Model::row_count(&m) == 1 {
            let ring = slint::Model::row_data(&m, 0).unwrap();
            if (on.rect.x, on.rect.y) == (ring.x as i32, ring.y as i32) {
                r.pad("a");
                return;
            }
        }
        r.pad("rb");
    }
    panic!("the ring never reached {label}");
}

fn labels_of(r: &Rig, c: &str) -> Vec<String> {
    iq_ui::dialogpad::dialog_under(&r.win, "x", c).unwrap().points.iter().map(|p| p.label.clone()).collect()
}

#[test]
fn the_new_game_box_by_pad() {
    let _g = SERIAL.lock().unwrap_or_else(|e| e.into_inner());
    let r = Rig::new("box3");
    r.st.borrow_mut().dialog = 3;
    refresh(&r.win, &r.st);
    r.pad("rb");
    let c = "MainWindow::m3";
    ring_on_box(&r, c);
    let labels = labels_of(&r, c);
    for want in ["9", "13", "19", "-", "+", "japanese", "chinese", "korean", "aga", "tromp-taylor", "OK", "Cancel"] {
        assert!(labels.contains(&want.to_string()), "{want} is reachable: {labels:?}");
    }
    press_labelled(&r, c, "13");
    assert_eq!(r.win.get_ng_size(), 13, "A on a size button");
    press_labelled(&r, c, "chinese");
    assert_eq!(r.win.get_ng_rules().as_str(), "chinese");
    let h = r.win.get_ng_handicap();
    press_labelled(&r, c, "+");
    assert_eq!(r.win.get_ng_handicap(), h + 1);
    press_labelled(&r, c, "-");
    assert_eq!(r.win.get_ng_handicap(), h);
    r.pad("start");
    assert_eq!(r.win.get_dialog(), 3, "Start opens no menu over a box");
    assert!(!r.win.get_menu_open());
    r.pad("b");
    assert_eq!(r.win.get_dialog(), 0, "B cancels");
    r.st.borrow_mut().dialog = 3;
    refresh(&r.win, &r.st);
    r.pad("rb");
    press_labelled(&r, c, "Cancel");
    assert_eq!(r.win.get_dialog(), 0, "Cancel by the ring");
    r.st.borrow_mut().dialog = 3;
    refresh(&r.win, &r.st);
    r.pad("rb");
    press_labelled(&r, c, "OK");
    assert_eq!(r.win.get_dialog(), 0, "OK by the ring");
}

#[test]
fn the_message_and_commentary_boxes_by_pad() {
    let _g = SERIAL.lock().unwrap_or_else(|e| e.into_inner());
    let r = Rig::new("box57");
    for (d, c) in [(5u8, "MainWindow::m5"), (7, "MainWindow::m7")] {
        r.st.borrow_mut().dialog = d;
        r.st.borrow_mut().dialog_text = "A line of text.\n".repeat(80);
        refresh(&r.win, &r.st);
        r.pad("rb");
        ring_on_box(&r, c);
        assert_eq!(labels_of(&r, c), vec!["Close".to_string()]);
        r.pad("rt");
        r.pad("lt");
        assert_eq!(r.win.get_dialog(), d as i32, "the triggers scroll; the box stays");
        r.pad("start");
        assert_eq!(r.win.get_dialog(), d as i32);
        assert!(!r.win.get_menu_open(), "Start opens no menu over a box");
        r.pad("a");
        assert_eq!(r.win.get_dialog(), 0, "A on Close");
        r.st.borrow_mut().dialog = d;
        refresh(&r.win, &r.st);
        r.pad("rb");
        r.pad("b");
        assert_eq!(r.win.get_dialog(), 0, "B closes");
    }
}

#[test]
fn the_about_box_by_pad() {
    let _g = SERIAL.lock().unwrap_or_else(|e| e.into_inner());
    let r = Rig::new("box4");
    r.win.invoke_menu_activated(go_ui::C_ABOUT as i32);
    assert_eq!(r.win.get_dialog(), 4);
    r.pad("rb");
    ring_on_box(&r, "AboutDialog");
    r.pad("a");
    assert_eq!(r.win.get_dialog(), 0, "A on its button");
    r.win.invoke_menu_activated(go_ui::C_ABOUT as i32);
    r.pad("b");
    assert_eq!(r.win.get_dialog(), 0, "B closes About");
}

#[test]
fn keyboard_chosen_shows_no_pad_prompt() {
    use iq_sgwplay::controls::Controls;
    let _g = SERIAL.lock().unwrap_or_else(|e| e.into_inner());
    let r = Rig::new("kbchosen");
    r.st.borrow_mut().pump_pads(Instant::now());
    let json = format!(
        r#"{{"game":"{}","mode":"local","seats":[{{"index":0,"kind":"here","device":"keyboard","screen":0,"name":"Ann"}},{{"index":1,"kind":"ai","device":"","screen":0,"name":""}}],"address":"","port":0,"password":"","name":"","extra":[]}}"#,
        go_ui::together_ui::GAME_ID
    );
    r.st.borrow_mut().apply_plan(&iq_sgwplay::seats::Plan::from_json(&json).unwrap());
    refresh(&r.win, &r.st);
    assert_eq!(r.st.borrow().controls, Controls::Keyboard);
    r.key(Key::F1);
    let card = r.win.get_card_text().to_string();
    for pad_word in ["Pad:", "D-pad", "R3", "LB + RB"] {
        assert!(!card.contains(pad_word), "{pad_word} on a keyboard player's card: {card}");
    }
    r.key(Key::F1);
    for b in ["right", "a", "start"] {
        r.pad(b);
    }
    assert!(r.st.borrow().pad_rings.is_empty(), "no ring");
    assert!(!r.win.get_menu_open(), "the pad's Start opens nothing after the keyboard was chosen");
    assert_eq!(r.win.get_pad_key().as_str(), "");
    r.st.borrow_mut().open_form(FormId::Ai);
    refresh(&r.win, &r.st);
    assert_eq!(r.win.get_form_sel(), -1, "no pad highlight in a form");
    r.st.borrow_mut().close_form();
    r.st.borrow_mut().choose_controls(Controls::Pad);
    refresh(&r.win, &r.st);
    let card = r.st.borrow().controls_text();
    assert!(card.contains("D-pad") && !card.contains("Ctrl+"), "{card}");
    r.pad("start");
    assert!(r.win.get_menu_open(), "the pad's Start opens the menu once the pad was chosen");
}
