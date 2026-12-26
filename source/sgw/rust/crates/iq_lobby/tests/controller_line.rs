// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use i_slint_backend_testing::ElementHandle;
use iq_lobby::{Controller, Room, StartRule};
use slint::platform::software_renderer::{MinimalSoftwareWindow, RepaintBufferType};
use slint::platform::{Platform, PointerEventButton, WindowAdapter, WindowEvent};
use slint::{ComponentHandle, PhysicalSize};
use std::rc::Rc;

slint::slint! {
    import { RoomDialog, RoomRow } from "ui/iq_lobby.slint";
    export { RoomRow }
    export component Demo inherits Window {
        in property <bool> room-open: true;
        in property <bool> room-ask-password;
        in property <string> room-password-why;
        in property <string> room-title;
        in property <string> room-head;
        in property <string> room-addresses;
        in property <[RoomRow]> room-rows;
        in property <string> room-settings;
        in property <string> room-status;
        in property <string> room-error;
        in property <bool> room-host;
        in property <bool> room-pick;
        in property <string> room-start-text;
        in property <string> room-leave-text;
        in property <bool> room-can-start;
        in property <bool> room-show-colour;
        in property <bool> room-show-extra;
        in property <string> room-calibrate-text;
        in property <string> room-controller-text;
        in property <string> room-controller-change;
        in-out property <int> calibrated: 0;
        in-out property <int> stepped: 0;
        in-out property <int> seat-clicks: 0;
        in-out property <int> started: 0;
        in-out property <int> cancelled: 0;
        dlg := RoomDialog {
            x: (parent.width - self.width) / 2;
            y: (parent.height - self.height) / 2;
            max-h: parent.height - 16px;
            title: root.room-title; head: root.room-head; addresses: root.room-addresses; rows: root.room-rows;
            settings: root.room-settings; status: root.room-status; error: root.room-error; host: root.room-host; pick: root.room-pick;
            start-text: root.room-start-text; leave-text: root.room-leave-text; can-start: root.room-can-start;
            show-colour: root.room-show-colour; extra-width: root.room-show-extra ? 120px : 0px;
            visible: root.room-open;
            ask-password: root.room-ask-password; password-why: root.room-password-why;
            calibrate-text: root.room-calibrate-text;
            controller-text: root.room-controller-text; controller-change: root.room-controller-change;
            calibrate => { root.calibrated += 1; }
            controller-step(d) => { root.stepped += d; }
            seat-clicked(i) => { root.seat-clicks += 1; }
            start => { root.started += 1; }
            cancel => { root.cancelled += 1; }
        }
    }
}

struct Plat(Rc<MinimalSoftwareWindow>);

impl Platform for Plat {
    fn create_window_adapter(&self) -> Result<Rc<dyn WindowAdapter>, slint::PlatformError> {
        Ok(self.0.clone())
    }
}

fn click_at(d: &Demo, x: f32, y: f32) {
    let position = slint::LogicalPosition::new(x, y);
    d.window().dispatch_event(WindowEvent::PointerMoved { position });
    d.window().dispatch_event(WindowEvent::PointerPressed { position, button: PointerEventButton::Left });
    d.window().dispatch_event(WindowEvent::PointerReleased { position, button: PointerEventButton::Left });
}

fn click(d: &Demo, label: &str) {
    let e = ElementHandle::find_by_accessible_label(d, label).next().unwrap_or_else(|| panic!("no {label}"));
    let (p, s) = (e.absolute_position(), e.size());
    click_at(d, p.x + s.width / 2.0, p.y + s.height / 2.0);
}

#[test]
fn a_click_on_the_controller_words_changes_nothing_only_the_chooser_does() {
    let win = MinimalSoftwareWindow::new(RepaintBufferType::NewBuffer);
    slint::platform::set_platform(Box::new(Plat(win.clone()))).unwrap();
    let d = Demo::new().unwrap();
    d.show().unwrap();
    win.set_size(PhysicalSize::new(1280, 720));
    let mut r = Room::guest("Ultimate", StartRule::HostDecides, "side", &["Player 1", "Player 2"], "Connecting ...");
    r.host_said("win", 0, 1, None);
    r.set_controller(0, Controller::Keyboard);
    r.set_my_controller(Controller::device("gamepad", true));
    r.words.calibrate = "Calibrate game pad".into();
    r.set_controller_choices(vec![("keys".into(), "Keyboard and mouse".into()), ("pad0".into(), "Xbox 360 Controller".into())], "pad0");
    r.set_pads_here(true);
    let v = r.view();
    iq_lobby::push_room!(d, RoomRow, Some(v.clone()));
    d.set_room_calibrate_text(v.calibrate_text.as_str().into());
    iq_lobby::push_room_controller!(d, &v);
    let line = ElementHandle::find_by_accessible_label(&d, "Controller: gamepad: calibrated").next().expect("the row's controller words");
    let (p, s) = (line.absolute_position(), line.size());
    for dx in [0.1f32, 0.5, 0.9] {
        click_at(&d, p.x + s.width * dx, p.y + s.height / 2.0);
    }
    assert_eq!((d.get_stepped(), d.get_calibrated(), d.get_seat_clicks(), d.get_started(), d.get_cancelled()), (0, 0, 0, 0, 0), "a click on the controller words does nothing");
    assert!(ElementHandle::find_by_accessible_label(&d, "Controller: Xbox 360 Controller").next().is_some());
    assert!(ElementHandle::find_by_accessible_label(&d, "Change controller:").next().is_some());
    click(&d, "Next controller");
    assert_eq!(d.get_stepped(), 1);
    click(&d, "Previous controller");
    assert_eq!(d.get_stepped(), 0);
    click(&d, "Calibrate game pad");
    assert_eq!((d.get_calibrated(), d.get_stepped()), (1, 0), "Calibrate starts calibration and leaves the controller alone");
}
