// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use i_slint_backend_testing::{AccessibleRole, ElementHandle};
use slint::platform::software_renderer::{MinimalSoftwareWindow, RepaintBufferType, Rgb565Pixel};
use slint::platform::{Platform, WindowAdapter};
use slint::{ComponentHandle, ModelRc, PhysicalSize, SharedString, VecModel};
use std::rc::Rc;

slint::slint! {
    import { RoomDialog, RoomRow, DisplayLine } from "ui/iq_lobby.slint";
    import { LobbyPanel, LobbyRow, LobbyData } from "../iq_ui/ui/lobby.slint";
    export { RoomRow, LobbyRow, LobbyData }
    export component Fit inherits Window {
        in property <length> fs: 16px;
        default-font-size: root.fs;
        in property <int> page: 0;
        in property <length> panel-w: 820px;
        in property <LobbyData> d;
        in property <string> layout-text;
        in property <string> table-text;
        in property <string> mode-words;
        in property <string> tell;
        in property <[int]> name-states;
        in property <[int]> pcolour-states;
        in property <[int]> join-pcolour-states;
        in property <bool> keys: true;
        in property <string> ok-why;
        in property <string> r-title;
        in property <string> r-head;
        in property <[RoomRow]> r-rows;
        in property <bool> r-host;
        in property <string> r-start;
        in property <string> r-leave;
        in property <string> r-calibrate;
        in property <string> r-display;
        in property <bool> r-ask-password;
        in property <string> r-add-text;
        in property <bool> r-add-open;
        in property <string> mt;
        in property <length> mfs: 0px;
        in property <int> mfw: 400;
        out property <length> mw: root.mfs > 0 ? m2.preferred-width : m1.preferred-width;
        m1 := Text { text: root.mt; font-weight: root.mfw; visible: false; }
        m2 := Text { text: root.mt; font-size: root.mfs > 0 ? root.mfs : 10px; font-weight: root.mfw; visible: false; }
        background: #3a4250;
        if root.page == 0: LobbyPanel {
            width: min(root.panel-w, root.width - 40px);
            height: min(640px, root.height - 40px);
            x: (parent.width - self.width) / 2;
            y: (parent.height - self.height) / 2;
            d: root.d;
            keys: root.keys;
            layout-text: root.layout-text;
            table-text: root.table-text;
            mode-words: root.mode-words;
            tell: root.tell;
            name-states: root.name-states;
            pcolour-states: root.pcolour-states;
            join-pcolour-states: root.join-pcolour-states;
            ok-why: root.ok-why;
        }
        if root.page == 1: RoomDialog {
            x: (parent.width - self.width) / 2;
            y: (parent.height - self.height) / 2;
            max-h: parent.height - 16px;
            title: root.r-title; head: root.r-head; rows: root.r-rows; host: root.r-host;
            start-text: root.r-start; leave-text: root.r-leave; calibrate-text: root.r-calibrate; display-text: root.r-display;
            ask-password: root.r-ask-password; password-why: "Wrong password: type it again.";
            add-text: root.r-add-text; add-open: root.r-add-open; add-device: "Gamepad 1 (Microsoft X-Box 360 pad)"; add-screen: "Monitor 2 (2560 x 1440)"; add-name: "Ed";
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
    let rgb: Vec<u8> = buf.iter().flat_map(|p| {
        let v = p.0;
        [((v >> 11) as u8) << 3, (((v >> 5) & 0x3f) as u8) << 2, ((v & 0x1f) as u8) << 3]
    }).collect();
    let f = std::fs::File::create(path).unwrap();
    let mut enc = png::Encoder::new(std::io::BufWriter::new(f), w, h);
    enc.set_color(png::ColorType::Rgb);
    enc.set_depth(png::BitDepth::Eight);
    enc.write_header().unwrap().write_image_data(&rgb).unwrap();
}

fn strings(v: &[&str]) -> ModelRc<SharedString> {
    ModelRc::new(VecModel::from(v.iter().map(|s| SharedString::from(*s)).collect::<Vec<_>>()))
}

fn ints(v: &[i32]) -> ModelRc<i32> {
    ModelRc::new(VecModel::from(v.to_vec()))
}

fn lobby(f: &Fit, host: bool, ok: &str) {
    let mut d = LobbyData::default();
    d.title = "Combat Flight Sim 1940: who is playing".into();
    d.head = "Combat Flight Sim 1940   4 seats".into();
    d.modes = strings(&["Join", "Host"]);
    d.mode = if host { 1 } else { 0 };
    d.join = !host;
    d.host = host;
    d.ok_text = ok.into();
    d.ok_enabled = true;
    d.addresses = "192.168.1.20".into();
    d.found = strings(&["Poker · hosted by Dana · 2 seats free · password · 192.168.1.20:7778", "my-desk:7778   (typed before)"]);
    d.found_sel = -1;
    d.found_focus = -1;
    d.seek_note = "Listening on this local network…".into();
    d.hint = "Hosting: type your name and click a colour; then how many others may join and, if you like, a password. Open the lobby: the others join from their own computers, and you press Start in the waiting room.".into();
    let row = LobbyRow { seat: "Pilot 1".into(), who: "You (the host)".into(), name: "Annabel".into(), screen: "Monitor 1".into(), colour: slint::Color::from_rgb_u8(0x2e, 0x7d, 0x32), focus: false, pad: false };
    d.rows = ModelRc::new(VecModel::from(vec![row]));
    f.set_d(d);
    f.set_name_states(ints(&[8]));
    f.set_pcolour_states(ints(&[1, 0, 0, 0, 0, 0, 0]));
    f.set_join_pcolour_states(ints(&[0, 1, 0, 0, 0, 0, 0]));
    f.set_mode_words(if host { "Host: you choose your seat, how many others may join and a password, then open the lobby." } else { "Join: pick a game from the list, or type the host's address." }.into());
    f.set_layout_text(if host { "Other players who may join: 5 (at most 5; the computer plays the rest)" } else { "" }.into());
    f.set_table_text(if host { "At the table: 6 seats, 4 computer players" } else { "" }.into());
    f.set_tell(if host { "On this local network: it is in their Join list (or they type 192.168.1.20)\nFrom further away, over Tailscale: they type my-desk (or 100.101.102.103)" } else { "" }.into());
    f.set_ok_why("".into());
    f.set_page(0);
}

fn room(f: &Fit, host: bool, start: &str, leave: &str, password: bool, add_open: bool) {
    let rows = vec![
        RoomRow { seat: "Car 1 (pole)".into(), who: "Ann (you, the host)".into(), ..Default::default() },
        RoomRow { seat: "Car 2".into(), who: "Cy (local network)".into(), ..Default::default() },
        RoomRow { seat: "Car 3".into(), who: "open: nobody yet".into(), ..Default::default() },
    ];
    f.set_r_title("Sim Racing: waiting room (host)".into());
    f.set_r_head("Hosting on port 47700. Players on this local network see this race in their lobby.".into());
    f.set_r_rows(ModelRc::new(VecModel::from(rows)));
    f.set_r_host(host);
    f.set_r_start(start.into());
    f.set_r_leave(leave.into());
    f.set_r_calibrate(if password { "" } else { "Calibrate controller" }.into());
    f.set_r_display(if password { "" } else { "Display" }.into());
    f.set_r_ask_password(password);
    f.set_r_add_text(if password { "" } else { "Add another player on this PC" }.into());
    f.set_r_add_open(add_open);
    f.set_page(1);
}

fn rect_of(f: &Fit, type_name: &str) -> (f32, f32, f32, f32) {
    let e = ElementHandle::find_by_element_type_name(f, type_name).next().unwrap_or_else(|| panic!("no {type_name}"));
    let (p, s) = (e.absolute_position(), e.size());
    (p.x, p.y, s.width, s.height)
}

fn measure(f: &Fit, text: &str, size: f32, weight: i32) -> f32 {
    f.set_mt(text.into());
    f.set_mfs(size);
    f.set_mfw(weight);
    f.get_mw()
}

fn check(f: &Fit, what: &str, frame: (f32, f32, f32, f32), win: (f32, f32), controls: &[(&str, Kind)], fails: &mut Vec<String>) {
    for (label, kind) in controls {
        let found: Vec<ElementHandle> = ElementHandle::find_by_accessible_label(f, label)
            .filter(|e| match kind {
                Kind::Button | Kind::RoomButton => e.accessible_role() == Some(AccessibleRole::Button),
                Kind::Words => e.accessible_role() == Some(AccessibleRole::Text),
            })
            .collect();
        if found.is_empty() {
            fails.push(format!("{what}: no {label:?} on the page"));
            continue;
        }
        for e in found {
            let (p, s) = (e.absolute_position(), e.size());
            let need = match kind {
                Kind::Button => measure(f, label, 0.0, 400) + 24.0,
                Kind::RoomButton => measure(f, label, 14.0, 700) + 28.0,
                Kind::Words => measure(f, label, 0.0, 400),
            };
            if s.width + 0.5 < need {
                fails.push(format!("{what}: {label:?} is {:.0} px wide, its words need {need:.0} px", s.width));
            }
            let (fx, fy, fw, fh) = frame;
            let inside = |x: f32, y: f32, w: f32, h: f32, ax: f32, ay: f32, aw: f32, ah: f32| x >= ax - 0.5 && y >= ay - 0.5 && x + w <= ax + aw + 0.5 && y + h <= ay + ah + 0.5;
            if !inside(p.x, p.y, s.width, s.height, fx, fy, fw, fh) {
                fails.push(format!("{what}: {label:?} at ({:.0}, {:.0}) {:.0} x {:.0} leaves its panel ({fx:.0}, {fy:.0}) {fw:.0} x {fh:.0}", p.x, p.y, s.width, s.height));
            }
            if !inside(p.x, p.y, s.width, s.height, 0.0, 0.0, win.0, win.1) {
                fails.push(format!("{what}: {label:?} leaves the {} x {} window", win.0, win.1));
            }
        }
    }
}

#[derive(Clone, Copy)]
enum Kind {
    Button,
    RoomButton,
    Words,
}

#[test]
fn every_button_label_fits_on_the_host_join_and_waiting_room_pages() {
    let (w, h) = (1280u32, 720u32);
    let win = MinimalSoftwareWindow::new(RepaintBufferType::NewBuffer);
    slint::platform::set_platform(Box::new(Plat(win.clone()))).unwrap();
    win.set_size(PhysicalSize::new(w, h));
    let f = Fit::new().unwrap();
    f.show().unwrap();
    let dir = std::env::var("IQ_LOBBY_SHOTS").map(std::path::PathBuf::from).unwrap_or_else(|_| std::env::temp_dir());
    std::fs::create_dir_all(&dir).unwrap();
    let mut fails = vec![];
    let win_size = (w as f32, h as f32);
    for fs in [13.0f32, 14.0, 16.0, 16.7] {
        f.set_fs(fs);
        lobby(&f, true, "Open the lobby");
        let frame = rect_of(&f, "LobbyPanel");
        let tag = format!("{fs}px");
        check(&f, &format!("Host page at {tag}"), frame, win_size, &[
            ("Open the lobby", Kind::Button),
            ("Cancel", Kind::Button),
            ("Other players who may join: 5 (at most 5; the computer plays the rest)", Kind::Words),
            ("At the table: 6 seats, 4 computer players", Kind::Words),
            ("You (the host)", Kind::Words),
        ], &mut fails);
        render(&win, w, h, &dir.join(format!("fit_host_{tag}.png")));
        lobby(&f, false, "Join");
        let frame = rect_of(&f, "LobbyPanel");
        check(&f, &format!("Join page at {tag}"), frame, win_size, &[
            ("Join", Kind::Button),
            ("Cancel", Kind::Button),
            ("Or type the host's address", Kind::Words),
            ("Your name", Kind::Words),
            ("Password", Kind::Words),
        ], &mut fails);
        render(&win, w, h, &dir.join(format!("fit_join_{tag}.png")));
        lobby(&f, false, "Start");
        check(&f, &format!("Start at {tag}"), rect_of(&f, "LobbyPanel"), win_size, &[("Start", Kind::Button)], &mut fails);
    }
    for (tag, host, start, leave, pw, add) in [
        ("host", true, "Start Game", "Cancel", false, false),
        ("host_add_open", true, "Start Game", "Cancel", false, true),
        ("guest", false, "", "Leave Table", false, false),
        ("racing", true, "Not ready (Enter, pad A)", "Cancel (Esc, pad B)", false, false),
        ("password", false, "", "Leave Table", true, false),
    ] {
        room(&f, host, start, leave, pw, add);
        let frame = rect_of(&f, "RoomDialog");
        let mut controls: Vec<(&str, Kind)> = vec![(leave, Kind::RoomButton)];
        if !start.is_empty() {
            controls.push((start, Kind::RoomButton));
        }
        if pw {
            controls.push(("Try again", Kind::RoomButton));
        } else {
            controls.push(("Calibrate controller", Kind::RoomButton));
            controls.push(("Display", Kind::RoomButton));
        }
        if add {
            controls.push(("Add", Kind::RoomButton));
            controls.push(("Close", Kind::RoomButton));
        }
        check(&f, &format!("waiting room ({tag})"), frame, win_size, &controls, &mut fails);
        render(&win, w, h, &dir.join(format!("fit_room_{tag}.png")));
    }
    assert!(fails.is_empty(), "labels that do not fit:\n{}", fails.join("\n"));
}
