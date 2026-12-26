// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use std::cell::RefCell;
use std::io;
use std::path::PathBuf;
use std::rc::Rc;

use i_slint_backend_testing::{ElementHandle, ElementQuery};
use iq_pad::hints::terms;
use iq_pad::InputKind;
use iq_sgwplay::pads::SharedPads;
use sgw::week::{Child, LaunchCmd, Menu, Spawner, Week, build_menu_with};
use slint::ComponentHandle;
use slint::platform::{Key, WindowEvent};

struct FakeChild;
impl Child for FakeChild {
    fn running(&mut self) -> bool {
        false
    }
}
#[derive(Clone, Default)]
struct Fake(Rc<RefCell<usize>>);
impl Spawner for Fake {
    fn spawn(&self, _cmd: &LaunchCmd) -> io::Result<Box<dyn Child>> {
        *self.0.borrow_mut() += 1;
        Ok(Box::new(FakeChild))
    }
}

fn click(menu: &Menu, label: &str) {
    let b = ElementHandle::find_by_accessible_label(menu, label).next().unwrap_or_else(|| panic!("no button {label}"));
    let (p, s) = (b.absolute_position(), b.size());
    use slint::platform::PointerEventButton;
    let pos = slint::LogicalPosition::new(p.x + s.width / 2.0, p.y + s.height / 2.0);
    let w = menu.window();
    w.dispatch_event(WindowEvent::PointerMoved { position: pos });
    w.dispatch_event(WindowEvent::PointerPressed { position: pos, button: PointerEventButton::Left });
    w.dispatch_event(WindowEvent::PointerReleased { position: pos, button: PointerEventButton::Left });
}

fn hint_lines(menu: &Menu) -> Vec<String> {
    ElementQuery::from_root(menu)
        .match_descendants()
        .match_accessible_role(i_slint_backend_testing::AccessibleRole::Text)
        .find_all()
        .into_iter()
        .filter(|e| e.size().width > 0.0 && e.size().height > 0.0)
        .filter_map(|e| e.accessible_label().map(|s| s.to_string()))
        .filter(|t| t.starts_with("Pad:") || t.starts_with("Enter:") || t.contains("R3") || t.contains("Esc: back"))
        .collect()
}

fn key(menu: &Menu, t: &str) {
    let t: slint::SharedString = t.into();
    menu.window().dispatch_event(WindowEvent::KeyPressed { text: t.clone() });
    menu.window().dispatch_event(WindowEvent::KeyReleased { text: t });
}

#[test]
fn the_week_window_names_the_controller_last_touched() {
    i_slint_backend_testing::init_no_event_loop();
    let home = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("sgw_hints_kind_{}", std::process::id()));
    std::fs::create_dir_all(&home).unwrap();
    unsafe {
        iq_common::test_support::isolate_home(&home);
        std::env::set_var("XDG_CONFIG_HOME", home.join(".config"));
        std::env::set_var("SGW_TODAY", "WED");
        std::env::set_var("SGW_NAME", "Ann");
    }
    let pads = SharedPads::new();
    let week = Week::new(Box::new(Fake::default()), PathBuf::from("/fake/path/sgw"), Some(PathBuf::from("/fake/suite")));
    let (menu, _t, ctl) = build_menu_with(week, Box::new(pads.clone()), false);
    menu.show().unwrap();
    pads.plug("/dev/pad1", "Pad One");
    pads.press("/dev/pad1", "down");
    ctl.pump();
    click(&menu, "Wednesday Kramnik Chess");
    ctl.pump();
    assert!(menu.get_choice_open(), "the Single player / Multiplayer choice");
    let lines = hint_lines(&menu);
    assert!(lines.iter().any(|l| l.starts_with("Pad:")), "{lines:?}");
    for l in &lines {
        terms::assert_for(InputKind::Pad, "the week window's hint", l);
    }
    key(&menu, &String::from(char::from(Key::LeftArrow)));
    let lines = hint_lines(&menu);
    assert!(lines.iter().any(|l| l.starts_with("Enter:")), "{lines:?}");
    for l in &lines {
        terms::assert_for(InputKind::KeyboardMouse, "the week window's hint", l);
    }
    key(&menu, &String::from(char::from(Key::F1)));
    let v = ctl.help_view().expect("the help is open");
    assert!(v.devices.iter().all(|d| matches!(d, iq_help::Device::Keyboard | iq_help::Device::Mouse)), "{:?}", v.devices);
    key(&menu, &String::from(char::from(Key::Escape)));
    pads.press("/dev/pad1", "left");
    ctl.pump();
    let lines = hint_lines(&menu);
    assert!(lines.iter().any(|l| l.starts_with("Pad:")), "after a pad press the pad's words again: {lines:?}");
}
