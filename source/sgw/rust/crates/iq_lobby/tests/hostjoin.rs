// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use i_slint_backend_testing::ElementHandle;
use iq_lobby::{AddHere, Controller, Member, Room, StartRule};
use slint::platform::software_renderer::{MinimalSoftwareWindow, RepaintBufferType, Rgb565Pixel};
use slint::platform::{Platform, WindowAdapter};
use slint::{ComponentHandle, PhysicalSize};
use std::rc::Rc;

slint::slint! {
    import { RoomDialog, RoomRow } from "ui/iq_lobby.slint";
    export { RoomRow }
    export component Demo inherits Window {
        in property <bool> room-open: true;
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
        in property <bool> room-ask-password;
        in property <string> room-password-why;
        in property <string> room-add-text;
        in property <bool> room-add-open;
        in property <string> room-add-device;
        in property <string> room-add-screen;
        in property <string> room-add-name;
        in property <string> room-add-note;
        in-out property <int> toggled: 0;
        in-out property <string> stepped;
        in-out property <string> named;
        in-out property <int> confirmed: 0;
        background: #3a4250;
        dlg := RoomDialog {
            x: (parent.width - self.width) / 2;
            y: (parent.height - self.height) / 2;
            max-h: parent.height - 16px;
            visible: root.room-open;
            title: root.room-title; head: root.room-head; addresses: root.room-addresses; rows: root.room-rows;
            settings: root.room-settings; status: root.room-status; error: root.room-error; host: root.room-host; pick: root.room-pick;
            start-text: root.room-start-text; leave-text: root.room-leave-text; can-start: root.room-can-start;
            show-colour: root.room-show-colour; extra-width: root.room-show-extra ? 120px : 0px;
            ask-password: root.room-ask-password; password-why: root.room-password-why;
            add-text: root.room-add-text; add-open: root.room-add-open; add-device: root.room-add-device;
            add-screen: root.room-add-screen; add-name: root.room-add-name; add-note: root.room-add-note;
            add-toggle => { root.toggled += 1; }
            add-step(w, d) => { root.stepped = w + ":" + d; }
            add-name-edited(t) => { root.named = t; }
            add-confirm => { root.confirmed += 1; }
        }
    }
}

struct Plat(Rc<MinimalSoftwareWindow>);

impl Platform for Plat {
    fn create_window_adapter(&self) -> Result<Rc<dyn WindowAdapter>, slint::PlatformError> {
        Ok(self.0.clone())
    }
}

fn render(win: &MinimalSoftwareWindow, w: u32, h: u32, path: &std::path::Path) {
    let mut buf = vec![Rgb565Pixel::default(); (w * h) as usize];
    win.request_redraw();
    win.draw_if_needed(|r| {
        r.render(&mut buf, w as usize);
    });
    let rgb: Vec<u8> = buf
        .iter()
        .flat_map(|p| {
            let v = p.0;
            [((v >> 11) as u8) << 3, (((v >> 5) & 0x3f) as u8) << 2, ((v & 0x1f) as u8) << 3]
        })
        .collect();
    let f = std::fs::File::create(path).unwrap();
    let mut enc = png::Encoder::new(std::io::BufWriter::new(f), w, h);
    enc.set_color(png::ColorType::Rgb);
    enc.set_depth(png::BitDepth::Eight);
    enc.write_header().unwrap().write_image_data(&rgb).unwrap();
}

fn push(d: &Demo, r: &Room) {
    let v = r.view();
    iq_lobby::push_room!(d, RoomRow, Some(v.clone()));
    iq_lobby::push_room_add!(d, &v);
}

fn click(d: &Demo, label: &str) {
    use slint::platform::{PointerEventButton, WindowEvent};
    let e = ElementHandle::find_by_accessible_label(d, label).next().unwrap_or_else(|| panic!("no {label}"));
    let (p, s) = (e.absolute_position(), e.size());
    let position = slint::LogicalPosition::new(p.x + s.width / 2.0, p.y + s.height / 2.0);
    d.window().dispatch_event(WindowEvent::PointerMoved { position });
    d.window().dispatch_event(WindowEvent::PointerPressed { position, button: PointerEventButton::Left });
    d.window().dispatch_event(WindowEvent::PointerReleased { position, button: PointerEventButton::Left });
}

const PALETTE: [(u8, u8, u8); 6] = [(230, 159, 0), (86, 180, 233), (0, 158, 115), (240, 228, 66), (213, 94, 0), (204, 121, 167)];

fn host_room() -> Room {
    let seats = ["Seat 1", "Seat 2", "Seat 3", "Seat 4", "Seat 5", "Seat 6"];
    let mut r = Room::host("Poker", StartRule::HostDecides, "Ann", &seats, 0, Some(PALETTE[0]), 47820, vec![("192.168.1.20".into(), "local network".into()), ("my-desk or 100.101.102.103".into(), "Tailscale".into())]);
    for (k, (n, ctl)) in [("Bo", "gamepad"), ("Cy", "keyboard"), ("Di", "keyboard"), ("Ed", "gamepad")].iter().enumerate() {
        r.joined(k + 1, n, Some(PALETTE[k + 1]));
        r.set_controller(k + 1, if *ctl == "keyboard" { Controller::Keyboard } else { Controller::Kind(ctl.to_string()) });
    }
    r.add_here = Some(AddHere::new(vec![("pad2".into(), "Gamepad 2".into())], vec!["Monitor 1".into(), "Monitor 2".into()]));
    r
}

#[test]
fn one_list_and_the_quiet_add_control() {
    let win = MinimalSoftwareWindow::new(RepaintBufferType::NewBuffer);
    slint::platform::set_platform(Box::new(Plat(win.clone()))).unwrap();
    let dir = std::env::var("HOSTJOIN_SHOTS").map(std::path::PathBuf::from).unwrap_or_else(|_| std::env::temp_dir().join("hostjoin_shots"));
    std::fs::create_dir_all(&dir).unwrap();
    let (w, h) = (1280u32, 800u32);
    win.set_size(PhysicalSize::new(w, h));
    let d = Demo::new().unwrap();
    d.show().unwrap();

    let mut bridge = Room::host("Bridge", StartRule::HostDecides, "Dana", &["North", "East", "South", "West"], 2, None, 47931, vec![]);
    bridge.joined(0, "Gus", None);
    push(&d, &bridge);
    assert!(ElementHandle::find_by_accessible_label(&d, iq_lobby::addhere::LINK).next().is_none(), "Bridge as before: no link");

    let mut r = host_room();
    let v = r.view();
    assert_eq!(v.rows.iter().map(|x| x.who.as_str()).collect::<Vec<_>>(), ["Ann (you, the host)", "Bo", "Cy", "Di", "Ed", "open: nobody yet (the computer plays it if left empty)"]);
    assert_eq!((v.add_text.as_str(), v.add_open), (iq_lobby::addhere::LINK, false));
    push(&d, &r);
    render(&win, w, h, &dir.join("room_host_mix_link_collapsed.png"));
    assert!(ElementHandle::find_by_accessible_label(&d, "Add").next().is_none(), "collapsed: no panel");
    click(&d, iq_lobby::addhere::LINK);
    assert_eq!(d.get_toggled(), 1, "the link opens the panel");

    r.add_toggle();
    r.add_name("Fay");
    push(&d, &r);
    render(&win, w, h, &dir.join("room_host_add_open.png"));
    for l in ["Played with: next", "Monitor: back", "Name of the other player", "Add", "Close"] {
        assert!(ElementHandle::find_by_accessible_label(&d, l).next().is_some(), "{l} in the open panel");
    }
    click(&d, "Monitor: back");
    click(&d, "Add");
    assert_eq!((d.get_stepped().as_str(), d.get_confirmed()), ("1:-1", 1));
    let req = r.add_confirm().expect("a request");
    assert_eq!((req.device.as_str(), req.screen, req.name.as_str()), ("pad2", 1, "Fay"));
    r.joined(5, "Fay", Some(PALETTE[5]));
    assert_eq!(r.view().add_text, "", "no free seat: no link");

    let mut g = Room::guest("Poker", StartRule::HostDecides, "Cy", &["Seat 1", "Seat 2", "Seat 3", "Seat 4"], "Connecting to my-desk:47820 ...");
    g.add_here = Some(AddHere::new(vec![], vec!["Monitor 1".into()]));
    assert_eq!(g.view().add_text, "", "not before the host answers");
    g.host_said("Ann", 0, 1, Some(PALETTE[2]));
    g.set_member(0, Some(Member::person("Ann", Some(PALETTE[0]))));
    g.set_connected(true);
    assert_eq!(g.view().add_text, iq_lobby::addhere::LINK);
    g.add_toggle();
    push(&d, &g);
    render(&win, w, h, &dir.join("room_guest_add_no_pad.png"));
    assert_eq!(g.view().add_note, iq_lobby::addhere::NO_DEVICE, "no free pad: plug one in");
    assert!(g.add_confirm().is_none());
}
