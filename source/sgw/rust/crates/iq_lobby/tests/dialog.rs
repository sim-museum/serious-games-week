// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use i_slint_backend_testing::ElementHandle;
use iq_lobby::{Member, Room, StartRule};
use slint::platform::software_renderer::{MinimalSoftwareWindow, RepaintBufferType, Rgb565Pixel};
use slint::platform::{Platform, WindowAdapter};
use slint::{ComponentHandle, PhysicalSize};
use std::rc::Rc;

slint::slint! {
    import { RoomDialog, RoomRow, DisplayLine } from "ui/iq_lobby.slint";
    export { RoomRow, DisplayLine }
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
        in property <string> room-task;
        in property <string> room-task-detail;
        in property <bool> room-task-choose;
        in property <string> room-task-hint;
        in property <string> room-calibrate-text;
        in property <string> room-display-text;
        in property <bool> room-display-open;
        in property <[DisplayLine]> room-display-rows;
        in property <int> room-display-at;
        in property <string> room-display-keys;
        in-out property <int> task-stepped: 0;
        in-out property <int> calibrated: 0;
        in-out property <int> displayed: 0;
        in-out property <string> display-stepped;
        in-out property <int> display-moved: 0;
        in-out property <int> display-done: 0;
        in-out property <int> started: 0;
        in-out property <string> retried: "";
        in-out property <int> cancelled: 0;
        out property <length> dlg-x: dlg.x;
        out property <length> dlg-y: dlg.y;
        out property <length> dlg-w: dlg.width;
        out property <length> dlg-h: dlg.height;
        out property <bool> dlg-scrolls: dlg.scrolls;
        out property <length> dlg-scroll-y: dlg.scroll-y;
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
            task: root.room-task; task-detail: root.room-task-detail; task-choose: root.room-task-choose; task-hint: root.room-task-hint;
            calibrate-text: root.room-calibrate-text; display-text: root.room-display-text;
            display-open: root.room-display-open; display-rows: root.room-display-rows; display-at: root.room-display-at; display-keys: root.room-display-keys;
            task-step(d) => { root.task-stepped += d; }
            calibrate => { root.calibrated += 1; }
            display => { root.displayed += 1; }
            display-step(i, d) => { root.display-stepped = i + ":" + d; }
            display-move(d) => { root.display-moved += d; }
            display-done => { root.display-done += 1; }
            password-retry(t) => { root.retried = t; }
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

fn bridge_room() -> Room {
    let mut r = Room::host("Bridge", StartRule::HostDecides, "Dana", &["North", "East", "South", "West"], 2, None, 47931, vec![("192.168.1.5".into(), "local network".into())]);
    r.set_member(1, Some(Member::computer("the computer (the lobby gave it this seat)")));
    r.joined(0, "Gus", None);
    r
}

fn racing_room() -> Room {
    let palette = [(230, 159, 0), (86, 180, 233), (0, 158, 115), (204, 121, 167)];
    let seats = ["Car 1", "Car 2", "Car 3", "Car 4", "Car 5", "Car 6"];
    let mut r = Room::host("Sim Racing", StartRule::EveryoneReady, "Ann", &seats, 0, Some(palette[0]), 47840, vec![("192.168.1.5".into(), "local network".into()), ("100.64.0.7".into(), "Tailscale".into())]);
    r.words.start = "Start (Enter, pad A)".into();
    r.words.not_ready = "Not ready (Enter, pad A)".into();
    r.words.cancel = "Cancel (Esc, pad B)".into();
    for (i, n) in ["Bo", "Cy", "Di"].iter().enumerate() {
        r.joined(i + 1, n, Some(palette[i + 1]));
        if let Some(m) = r.who[i + 1].as_mut() {
            m.extra = "Roadster".into();
        }
    }
    r.ready_from(2, true);
    r.settings = vec!["Set by the host (Ann):".into(), "Track: the coast road, 5 laps.".into(), "Weather: dry.".into()];
    r
}

#[derive(Debug)]
struct Geo {
    dlg: (f32, f32, f32, f32),
    buttons: Vec<(String, f32, f32, f32, f32)>,
}

fn geometry(d: &Demo, labels: &[&str]) -> Geo {
    let dlg = (d.get_dlg_x(), d.get_dlg_y(), d.get_dlg_w(), d.get_dlg_h());
    let buttons = labels
        .iter()
        .map(|l| {
            let e = ElementHandle::find_by_accessible_label(d, l).next().unwrap_or_else(|| panic!("no button {l}"));
            let (p, s) = (e.absolute_position(), e.size());
            (l.to_string(), p.x, p.y, s.width, s.height)
        })
        .collect();
    Geo { dlg, buttons }
}

fn click(d: &Demo, label: &str) {
    use slint::platform::{PointerEventButton, WindowEvent};
    let e = ElementHandle::find_by_accessible_label(d, label).next().unwrap();
    let (p, s) = (e.absolute_position(), e.size());
    let position = slint::LogicalPosition::new(p.x + s.width / 2.0, p.y + s.height / 2.0);
    d.window().dispatch_event(WindowEvent::PointerMoved { position });
    d.window().dispatch_event(WindowEvent::PointerPressed { position, button: PointerEventButton::Left });
    d.window().dispatch_event(WindowEvent::PointerReleased { position, button: PointerEventButton::Left });
}

#[test]
fn the_dialog_at_1280x720_and_1920x1080() {
    let win = MinimalSoftwareWindow::new(RepaintBufferType::NewBuffer);
    slint::platform::set_platform(Box::new(Plat(win.clone()))).unwrap();
    let dir = std::env::var("IQ_LOBBY_SHOTS").map(std::path::PathBuf::from).unwrap_or_else(|_| std::env::temp_dir().join("iq_lobby_shots"));
    std::fs::create_dir_all(&dir).unwrap();
    let d = Demo::new().unwrap();
    d.show().unwrap();
    for (w, h) in [(1280u32, 720u32), (1920, 1080)] {
        win.set_size(PhysicalSize::new(w, h));
        for (name, room, labels) in [("bridge", bridge_room(), ["Start Game", "Cancel"]), ("racing", racing_room(), ["Start (Enter, pad A)", "Cancel (Esc, pad B)"])] {
            iq_lobby::push_room!(d, RoomRow, Some(room.view()));
            render(&win, w, h, &dir.join(format!("room_{name}_{w}x{h}.png")));
            let g = geometry(&d, &labels);
            let (x, y, dw, dh) = g.dlg;
            let ctx = format!("{name} at {w}x{h}: {g:?}");
            assert!(x >= 0.0 && y >= 0.0 && x + dw <= w as f32 && y + dh <= h as f32, "the dialog is inside the window: {ctx}");
            assert!(((x + dw / 2.0) - w as f32 / 2.0).abs() < 1.0 && ((y + dh / 2.0) - h as f32 / 2.0).abs() < 1.0, "centred: {ctx}");
            assert_eq!(dw, 560.0, "Bridge's width: {ctx}");
            assert!(ElementHandle::find_by_accessible_label(&d, "Display").next().is_none(), "no new parts unless asked for");
            if name == "bridge" {
                assert!(dh >= 470.0, "Bridge's height at least: {ctx}");
            }
            for (l, bx, by, bw, bh) in &g.buttons {
                assert!(*bx >= x && *by >= y && bx + bw <= x + dw + 0.5 && by + bh <= y + dh + 0.5, "{l} inside the dialog: {ctx}");
                assert!(*bh == 32.0, "{l}: Bridge's button height: {ctx}");
            }
            let last = g.buttons.last().unwrap();
            assert!(((last.1 + last.3) - (x + dw - 14.0)).abs() < 0.5, "the last button at the dialog's right padding: {ctx}");
            assert!(((last.2 + last.4) - (y + dh - 14.0)).abs() < 0.5, "the buttons at the bottom padding: {ctx}");
            assert!(g.buttons[0].1 + g.buttons[0].3 <= last.1, "Start left of Cancel: {ctx}");
            if name == "racing" {
                assert!(dh > 470.0, "six rows, badges and settings: the dialog grows: {ctx}");
            }
        }
    }
    iq_lobby::push_room!(d, RoomRow, Some(bridge_room().view()));
    click(&d, "Start Game");
    click(&d, "Cancel");
    assert_eq!((d.get_started(), d.get_cancelled()), (1, 1));
    let mut g = Room::guest("Bridge", StartRule::HostDecides, "Gus", &["North", "East", "South", "West"], "Connecting ...");
    g.pick_seats = true;
    g.set_connected(true);
    iq_lobby::push_room!(d, RoomRow, Some(g.view()));
    assert!(ElementHandle::find_by_accessible_label(&d, "Start Game").next().is_none());
    assert!(ElementHandle::find_by_accessible_label(&d, "Leave Table").next().is_some());
    assert!(d.get_room_pick());
    let mut p = Room::guest("Go", StartRule::EveryoneReady, "Bo", &["Black", "White"], "Connecting to 192.168.1.5:47830 ...");
    p.rejoin = Some(("192.168.1.5".into(), 47830));
    p.left(None, iq_joinauth::WRONG);
    win.set_size(PhysicalSize::new(1280, 720));
    iq_lobby::push_room!(d, RoomRow, Some(p.view()));
    render(&win, 1280, 720, &dir.join("room_password_retry_1280x720.png"));
    let g = geometry(&d, &["Password", "Try again", "Leave Table"]);
    let (x, y, dw, dh) = g.dlg;
    for (l, bx, by, bw, bh) in &g.buttons {
        assert!(*bx >= x && *by >= y && bx + bw <= x + dw + 0.5 && by + bh <= y + dh + 0.5, "{l} inside the dialog: {g:?}");
    }
    use slint::platform::WindowEvent;
    for c in "fish".chars() {
        d.window().dispatch_event(WindowEvent::KeyPressed { text: c.to_string().into() });
        d.window().dispatch_event(WindowEvent::KeyReleased { text: c.to_string().into() });
    }
    click(&d, "Try again");
    assert_eq!(d.get_retried(), "fish", "the box has the focus; Try again hands its text to the game");
    d.set_retried("".into());
    d.window().dispatch_event(WindowEvent::KeyPressed { text: slint::platform::Key::Return.into() });
    assert_eq!(d.get_retried(), "fish", "Enter in the box tries again");
    assert!(p.password_retry().is_some());
    iq_lobby::push_room!(d, RoomRow, Some(p.view()));
    assert!(ElementHandle::find_by_accessible_label(&d, "Try again").next().is_none(), "connecting again: no box");
    iq_lobby::push_room!(d, RoomRow, None);
    assert!(!d.get_room_open());
}

#[test]
fn the_task_band_controllers_and_the_display_panel() {
    use iq_lobby::{Controller, DisplayPanel, Task};
    let win = MinimalSoftwareWindow::new(RepaintBufferType::NewBuffer);
    slint::platform::set_platform(Box::new(Plat(win.clone()))).unwrap();
    let dir = std::env::var("IQ_LOBBY_SHOTS").map(std::path::PathBuf::from).unwrap_or_else(|_| std::env::temp_dir().join("iq_lobby_shots"));
    std::fs::create_dir_all(&dir).unwrap();
    unsafe { std::env::set_var("XDG_CONFIG_HOME", dir.join("cfg")) };
    let d = Demo::new().unwrap();
    d.show().unwrap();
    win.set_size(PhysicalSize::new(1280, 720));
    let mut r = racing_room();
    r.settings = vec!["Set by the host (Ann): weather dry, damage on.".into()];
    r.tasks = vec!["Practice".into(), "Qualifying".into(), "Race".into(), "Skidpad".into()];
    r.task = Task::new("Race", "Coast road, 5 laps, 1967 cars");
    r.words.task_hint = "Tab or pad Y: another task".into();
    r.set_my_controller(Controller::device("wheel", true));
    r.set_controller(1, Controller::device("gamepad", false));
    r.set_controller(2, Controller::Keyboard);
    r.set_controller(3, Controller::device("joystick", true));
    let views = vec![("".to_string(), "the game's own view".to_string()), ("cockpit".into(), "cockpit view".into())];
    r.display = Some(DisplayPanel::new("Sim Racing", &["Ann".into()], views, vec!["Monitor 1 (1920 x 1080)".into(), "Monitor 2 (2560 x 1440)".into()]));
    let show = |r: &Room| {
        let v = r.view();
        iq_lobby::push_room!(d, RoomRow, Some(v.clone()));
        iq_lobby::push_room_plus!(d, DisplayLine, &v);
    };
    show(&r);
    render(&win, 1280, 720, &dir.join("room_plus_host_1280x720.png"));
    let g = geometry(&d, &["Previous task", "Next task", "Calibrate controller", "Display", "Start (Enter, pad A)", "Cancel (Esc, pad B)"]);
    let (x, y, dw, dh) = g.dlg;
    for (l, bx, by, bw, bh) in &g.buttons {
        assert!(*bx >= x && *by >= y && bx + bw <= x + dw + 0.5 && by + bh <= y + dh + 0.5, "{l} inside the dialog: {g:?}");
    }
    assert!(dh <= 704.0, "fits 720: {g:?}");
    assert!(ElementHandle::find_by_accessible_label(&d, "Task: Race").next().is_some());
    click(&d, "Next task");
    click(&d, "Calibrate controller");
    click(&d, "Display");
    assert_eq!((d.get_task_stepped(), d.get_calibrated(), d.get_displayed()), (1, 1, 1));
    r.display.as_mut().unwrap().open();
    r.display.as_mut().unwrap().step(1, 1);
    show(&r);
    render(&win, 1280, 720, &dir.join("room_plus_display_1280x720.png"));
    click(&d, "Window size: next");
    assert_eq!(d.get_display_stepped(), "1:1");
    use slint::platform::WindowEvent;
    d.window().dispatch_event(WindowEvent::KeyPressed { text: slint::platform::Key::DownArrow.into() });
    assert_eq!(d.get_display_moved(), 1, "the panel has the keyboard");
    click(&d, "Done");
    assert_eq!(d.get_display_done(), 1);
    let mut gst = Room::guest("Sim Racing", StartRule::HostDecides, "Bo", &["Grid 1", "Grid 2"], "Connecting ...");
    gst.guests_ready = true;
    gst.host_said("Ann", 0, 1, None);
    gst.host_task(Task::new("Race", "Coast road, 5 laps, 1967 cars"));
    gst.set_my_controller(Controller::Keyboard);
    show(&gst);
    render(&win, 1280, 720, &dir.join("room_plus_guest_1280x720.png"));
    assert!(ElementHandle::find_by_accessible_label(&d, "Next task").next().is_none());
    assert!(ElementHandle::find_by_accessible_label(&d, "Calibrate controller").next().is_none());
}

#[test]
fn the_button_row_is_always_in_sight() {
    use iq_lobby::{Controller, Task};
    let win = MinimalSoftwareWindow::new(RepaintBufferType::NewBuffer);
    slint::platform::set_platform(Box::new(Plat(win.clone()))).unwrap();
    let dir = std::env::var("IQ_LOBBY_SHOTS").map(std::path::PathBuf::from).unwrap_or_else(|_| std::env::temp_dir().join("iq_lobby_shots"));
    std::fs::create_dir_all(&dir).unwrap();
    let d = Demo::new().unwrap();
    d.show().unwrap();
    let seats: Vec<String> = (1..=8).map(|k| format!("Grid {k}")).collect();
    let seat_refs: Vec<&str> = seats.iter().map(String::as_str).collect();
    let mut r = Room::host("Sim Racing", StartRule::HostDecides, "host", &seat_refs, 0, Some((230, 159, 0)), 47700,
        vec![("d".into(), "Tailscale name".into()), ("100.101.102.103".into(), "Tailscale".into()), ("192.168.1.14".into(), "local network".into())]);
    for k in 1..6 {
        r.joined(k, &format!("driver {k}"), Some((86, 180, 233)));
        if let Some(m) = r.who[k].as_mut() { m.extra = "Gordini T16".into(); m.controller = Controller::from_wire("joystick:0"); }
    }
    r.set_my_controller(Controller::from_wire("joystick:0"));
    r.tasks = vec!["Practice".into(), "Race".into()];
    r.choose_task(Task::new("Race", "Watkins Glen, 3 laps, 1955 cars, 8 computer cars"));
    r.words.task_hint = "Race settings for the rest".into();
    r.settings = ["Your settings (every player gets them):", "Track: Watkins Glen", "Session: Race", "Laps: 3", "Opponents: 8 computer cars, pace 60%", "AI style: racecraft, aggression 50%", "Cars: 1955, modern tyres", "Weather: dry"].iter().map(|s| s.to_string()).collect();
    r.status_line = Some("1 of 1 joined player ready. Start Game is on when everybody who joined has pressed Ready. Controller not calibrated yet: host, side.".into());
    r.note = "Calibrate your controller: its clutch reads 100% with your feet off the pedals (a wrong axis, or the wrong way round). Press Calibrate controller (Back to the waiting room returns here).".into();
    d.set_room_calibrate_text("Calibrate controller".into());
    d.set_room_display_text("Display".into());
    let labels = ["Calibrate controller", "Display", "Start Game", "Cancel"];
    let mut scrolled = 0;
    for (w, h) in [(800u32, 600u32), (840, 450), (1024, 768), (1280, 720), (1920, 1080)] {
        win.set_size(PhysicalSize::new(w, h));
        iq_lobby::push_room!(d, RoomRow, Some(r.view()));
        d.set_room_calibrate_text("Calibrate controller".into());
        d.set_room_display_text("Display".into());
        render(&win, w, h, &dir.join(format!("room_scroll_{w}x{h}.png")));
        let g = geometry(&d, &labels);
        let (x, y, dw, dh) = g.dlg;
        let ctx = format!("{w}x{h}: {g:?} scrolls {}", d.get_dlg_scrolls());
        assert!(y >= 0.0 && y + dh <= h as f32 + 0.5, "the dialog is inside the window: {ctx}");
        for (l, bx, by, bw, bh) in &g.buttons {
            assert!(*bx >= x.max(0.0) && bx + bw <= (x + dw).min(w as f32) + 0.5, "{l} inside, across: {ctx}");
            assert!(*by >= y && by + bh <= (y + dh).min(h as f32) + 0.5, "{l} inside, down: {ctx}");
            assert!(((by + bh) - (y + dh - 14.0)).abs() < 0.5, "{l} at the bottom: {ctx}");
        }
        if d.get_dlg_scrolls() {
            scrolled += 1;
            use slint::platform::WindowEvent;
            let position = slint::LogicalPosition::new(x + dw / 2.0, y + dh / 3.0);
            d.window().dispatch_event(WindowEvent::PointerMoved { position });
            let task_y = || -d.get_dlg_scroll_y();
            let before = task_y();
            d.window().dispatch_event(WindowEvent::PointerScrolled { position, delta_x: 0.0, delta_y: -120.0 });
            assert!(task_y() < before, "the wheel scrolls the content: {before} -> {}: {ctx}", task_y());
            render(&win, w, h, &dir.join(format!("room_scroll_{w}x{h}_scrolled.png")));
            let g2 = geometry(&d, &labels);
            assert_eq!(g2.buttons.iter().map(|b| b.2).collect::<Vec<_>>(), g.buttons.iter().map(|b| b.2).collect::<Vec<_>>(), "the buttons do not move: {ctx}");
            d.window().dispatch_event(WindowEvent::PointerScrolled { position, delta_x: 0.0, delta_y: 120.0 });
        } else {
            assert!(h >= 1000, "the whole room fits only in the tall window: {ctx}");
        }
    }
    assert!(scrolled >= 3, "the smaller windows scroll");
    win.set_size(PhysicalSize::new(840, 450));
    iq_lobby::push_room!(d, RoomRow, Some(r.view()));
    d.set_room_calibrate_text("Calibrate controller".into());
    let (c, s) = (d.get_calibrated(), d.get_started());
    click(&d, "Calibrate controller");
    click(&d, "Start Game");
    assert_eq!((d.get_calibrated(), d.get_started()), (c + 1, s + 1));
}
