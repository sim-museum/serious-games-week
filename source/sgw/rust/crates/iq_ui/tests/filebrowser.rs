// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use std::cell::RefCell;
use std::path::{Path, PathBuf};
use std::rc::Rc;

use iq_common::files::{Event, FileBrowser, Mode, Outcome};
use iq_ui::{FbPlace, FbRow, FileBrowserData, FileBrowserDemo};
use slint::platform::{Key, WindowEvent};
use slint::{ComponentHandle, LogicalSize, SharedString};

struct St {
    b: FileBrowser,
    chosen: Option<PathBuf>,
    cancelled: bool,
}

fn show(win: &FileBrowserDemo, st: &St) {
    win.set_data(iq_ui::file_browser_data!(&st.b, FileBrowserData, FbRow, FbPlace));
}

fn wire(win: &FileBrowserDemo, st: &Rc<RefCell<St>>) {
    macro_rules! hook {
        ($on:ident, |$($arg:ident),*| $ev:expr) => {{
            let (w, s) = (win.as_weak(), st.clone());
            win.$on(move |$($arg),*| {
                let win = w.unwrap();
                let mut s = s.borrow_mut();
                match s.b.handle($ev) {
                    Outcome::Chosen(p) => {
                        s.chosen = Some(p);
                        win.set_shown(false);
                    }
                    _ => {}
                }
                show(&win, &s);
            });
        }};
    }
    hook!(on_select, |i| iq_ui::filebrowser::event_for("select", i));
    hook!(on_open_row, |i| iq_ui::filebrowser::event_for("open", i));
    hook!(on_up, | | Event::Up);
    hook!(on_place, |i| iq_ui::filebrowser::event_for("place", i));
    hook!(on_navigate, |n| Event::Navigate(n));
    hook!(on_activate, | | Event::Activate);
    hook!(on_choose, | | Event::Accept);
    hook!(on_name_edited, |t| Event::NameEdited(t.to_string()));
    hook!(on_confirm_yes, | | Event::ConfirmYes);
    hook!(on_confirm_no, | | Event::ConfirmNo);
    let (w, s) = (win.as_weak(), st.clone());
    win.on_cancel(move || {
        s.borrow_mut().cancelled = true;
        w.unwrap().set_shown(false);
    });
}

fn key(win: &FileBrowserDemo, text: impl Into<SharedString>) {
    let t: SharedString = text.into();
    win.window().dispatch_event(WindowEvent::KeyPressed { text: t.clone() });
    win.window().dispatch_event(WindowEvent::KeyReleased { text: t });
}

fn special(win: &FileBrowserDemo, k: Key) {
    key(win, char::from(k).to_string());
}

fn type_text(win: &FileBrowserDemo, s: &str) {
    for c in s.chars() {
        key(win, c.to_string());
    }
}

fn scratch(tag: &str) -> PathBuf {
    let base = std::env::var_os("TEST_SCRATCH").map_or_else(|| PathBuf::from(env!("CARGO_TARGET_TMPDIR")), PathBuf::from);
    let d = base.join(format!("iq_ui_fb_{tag}_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).unwrap();
    d
}

fn open(mode: Mode, dir: &Path, name: &str) -> (FileBrowserDemo, Rc<RefCell<St>>) {
    let win = FileBrowserDemo::new().unwrap();
    win.window().set_size(LogicalSize::new(1000.0, 700.0));
    let start = if name.is_empty() { dir.to_path_buf() } else { dir.join(name) };
    let b = FileBrowser::new(mode, if mode == Mode::Open { "Load" } else { "Save" }, &start, &["pgn"], vec![]);
    let st = Rc::new(RefCell::new(St { b, chosen: None, cancelled: false }));
    wire(&win, &st);
    win.set_shown(false);
    show(&win, &st.borrow());
    win.set_shown(true);
    win.show().unwrap();
    (win, st)
}

#[test]
fn keyboard_and_mouse_open_save_and_overwrite() {
    i_slint_backend_testing::init_no_event_loop();
    let d = scratch("all");
    std::fs::create_dir_all(d.join("sub")).unwrap();
    std::fs::write(d.join("sub/g.pgn"), "x").unwrap();
    std::fs::write(d.join("old.pgn"), "old").unwrap();
    use slint::Model;

    let (win, st) = open(Mode::Open, &d, "");
    assert_eq!(win.get_data().rows.row_count(), 2);
    assert_eq!(win.get_data().rows.row_data(0).unwrap().name.as_str(), "sub");
    assert!(win.get_data().rows.row_data(0).unwrap().is_dir);
    special(&win, Key::DownArrow);
    assert_eq!(win.get_data().selected, 0);
    special(&win, Key::Return);
    assert_eq!(st.borrow().b.dir(), d.join("sub"));
    special(&win, Key::Backspace);
    assert_eq!(st.borrow().b.dir(), d, "Backspace goes up");
    assert_eq!(win.get_data().selected, 0, "the folder we left is selected");
    special(&win, Key::Return);
    special(&win, Key::DownArrow);
    special(&win, Key::Return);
    assert_eq!(st.borrow().chosen, Some(d.join("sub/g.pgn")));
    drop(win);

    let (win, st) = open(Mode::Open, &d, "");
    let pos = slint::LogicalPosition::new(400.0, 70.0 + 78.0 + 1.0 + 14.0);
    let click = |win: &FileBrowserDemo| {
        win.window().dispatch_event(WindowEvent::PointerMoved { position: pos });
        win.window().dispatch_event(WindowEvent::PointerPressed { position: pos, button: slint::platform::PointerEventButton::Left });
        win.window().dispatch_event(WindowEvent::PointerReleased { position: pos, button: slint::platform::PointerEventButton::Left });
    };
    click(&win);
    assert_eq!(st.borrow().b.selected(), Some(0), "a click selects");
    assert_eq!(st.borrow().b.dir(), d);
    click(&win);
    assert_eq!(st.borrow().b.dir(), d.join("sub"), "a double click opens the folder");
    drop(win);

    let (win, st) = open(Mode::Open, &d, "");
    special(&win, Key::Escape);
    assert!(st.borrow().cancelled);
    drop(win);

    let (win, st) = open(Mode::Save, &d, "game.pgn");
    assert_eq!(win.get_data().name.as_str(), "game.pgn");
    assert_eq!(win.get_data().ok_text.as_str(), "Save");
    type_text(&win, "oldx");
    special(&win, Key::Backspace);
    assert_eq!(st.borrow().b.dir(), d, "Backspace edits the name, it does not go up");
    assert_eq!(st.borrow().b.name(), "old");
    special(&win, Key::Return);
    assert!(st.borrow().chosen.is_none(), "an existing file asks first");
    assert_eq!(win.get_data().confirm.as_str(), "old.pgn already exists. Replace it?");
    special(&win, Key::Escape);
    assert!(!st.borrow().cancelled, "Esc answers the question only");
    assert_eq!(win.get_data().confirm.as_str(), "");
    special(&win, Key::Return);
    assert!(win.get_data().confirm.as_str().starts_with("old.pgn"));
    special(&win, Key::Return);
    assert_eq!(st.borrow().chosen, Some(d.join("old.pgn")));
    drop(win);

    let (win, st) = open(Mode::Save, &d, "x.pgn");
    type_text(&win, "/y");
    special(&win, Key::Return);
    assert!(st.borrow().chosen.is_none());
    assert!(win.get_data().error.as_str().contains("slash"), "{}", win.get_data().error);
    drop(win);

    std::fs::remove_dir_all(&d).unwrap();
}
