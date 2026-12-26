// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use iq_help::{Binding, Book, Click, Device, Help, HelpKey, Outcome, SECTIONS, add_command_topics, audit, pad_key};
use iq_ui::{HelpCallout, HelpData, HelpDemo, HelpLegendRow, HelpPart, HelpTreeRow};
use slint::platform::software_renderer::{MinimalSoftwareWindow, RepaintBufferType};
use slint::platform::{Platform, WindowAdapter};
use slint::{ComponentHandle, PhysicalSize, Rgb8Pixel, SharedPixelBuffer};
use std::cell::{Cell, RefCell};
use std::path::{Path, PathBuf};
use std::rc::Rc;

iq_ui::help_bridge!(HelpDemo);

#[allow(dead_code)]
fn _types(_: HelpPart, _: HelpCallout, _: HelpLegendRow, _: HelpTreeRow) {}

struct ShotPlatform(Rc<MinimalSoftwareWindow>, Rc<Cell<usize>>);

impl Platform for ShotPlatform {
    fn create_window_adapter(&self) -> Result<Rc<dyn WindowAdapter>, slint::PlatformError> {
        self.1.set(self.1.get() + 1);
        Ok(self.0.clone())
    }
}

fn shot(win: &MinimalSoftwareWindow, path: &Path) {
    let (w, h) = (1280u32, 800u32);
    win.set_size(PhysicalSize::new(w, h));
    let mut buf = SharedPixelBuffer::<Rgb8Pixel>::new(w, h);
    for _ in 0..3 {
        slint::platform::update_timers_and_animations();
        win.request_redraw();
        win.draw_if_needed(|r| {
            r.render(buf.make_mut_slice(), w as usize);
        });
    }
    let img = iq_vision::Rgb { width: w as usize, height: h as usize, data: buf.as_bytes().to_vec() };
    std::fs::write(path, img.to_png()).unwrap();
}

fn sample_book() -> Book {
    let mut t = String::from("% Sample game\n");
    for (id, title) in SECTIONS {
        t.push_str(&format!("# {id} | {title}\nWhat {title} is about, in two short lines.\n\n- a first point\n- a second point\n"));
    }
    t.push_str("## rules.board | The board\nNineteen lines each way.\n### rules.board.edge | The edge\nStones on the edge have fewer liberties.\n");
    t.push_str("@context board | Playing on the board -> rules.board\nYou are playing a game. Click a point to play.\n\n- Your clock runs on your turn.\n- Esc opens the game menu.\n");
    Book::parse(&t).unwrap()
}

fn sample_bindings() -> Vec<Binding> {
    vec![
        Binding::key("F1", "help").group("Everywhere"),
        Binding::key("Esc", "game menu").group("Everywhere"),
        Binding::key("Ctrl+K", "search every command").group("Everywhere"),
        Binding::keys(&["Num1", "Num2", "Num3", "Num4", "Num5", "Num6", "Num7", "Num8", "Num9"], "zoom").shown("Numpad 1-9").group("Everywhere"),
        Binding::key("Ctrl+Z", "undo").group("Board"),
        Binding::key("P", "pass").group("Board"),
        Binding::keys(&["Left", "Z"], "one move back").group("Board"),
        Binding::keys(&["Right", "X"], "one move on").group("Board"),
        Binding::key("Shift+Space", "analyse quietly").group("Board"),
        Binding::mouse("Left", "play on a point"),
        Binding::mouse("Wheel", "step through the moves"),
        Binding::mouse("Move", "preview a move"),
        Binding::pad("Dpad", "move your ring"),
        Binding::pad("A", "play there"),
        Binding::pad("X", "pass"),
        Binding::pad("Start", "the game menu"),
        Binding::pad("Back", "help"),
        Binding::pad("LB+RB", "who is playing"),
        Binding::pad("R3", "pick with the pad"),
        Binding::wheel("Steer", "steer"),
        Binding::wheel("Throttle", "accelerate"),
        Binding::wheel("Brake", "brake"),
        Binding::wheel("PaddleRight", "shift up"),
        Binding::wheel("PaddleLeft", "shift down"),
        Binding::stick("Stick", "pitch and roll"),
        Binding::stick("Trigger", "fire"),
        Binding::stick("ThrottleLever", "engine power"),
        Binding::stick("Rudder", "yaw"),
    ]
}

#[test]
fn the_help_draws_its_pages_and_takes_keys_pad_and_clicks() {
    let out: PathBuf = std::env::var("HELP_SHOTS").map(PathBuf::from).unwrap_or_else(|_| Path::new(env!("CARGO_TARGET_TMPDIR")).join("help_shots"));
    std::fs::create_dir_all(&out).unwrap();
    let mw = MinimalSoftwareWindow::new(RepaintBufferType::NewBuffer);
    let made = Rc::new(Cell::new(0usize));
    slint::platform::set_platform(Box::new(ShotPlatform(mw.clone(), made.clone()))).unwrap();
    let win = HelpDemo::new().unwrap();
    win.show().unwrap();
    let windows_before = made.get();

    let mut book = sample_book();
    let ctx = vec![("board", sample_bindings())];
    add_command_topics(&mut book, &ctx);
    assert_eq!(audit(&book, &ctx), Vec::<String>::new());
    let help = Rc::new(RefCell::new(Help::new(book)));
    help.borrow_mut().open_at("board", sample_bindings(), &Device::ALL, false);
    {
        let (w, h) = (win.as_weak(), help.clone());
        help_clicks(&win, move |c| {
            if h.borrow_mut().click(c) == Outcome::Close {
                h.borrow_mut().close();
            }
            help_push(&w.unwrap(), &h.borrow().view());
        });
    }
    let push = || help_push(&win, &help.borrow().view());
    push();
    shot(&mw, &out.join("1_context.png"));
    help.borrow_mut().key(iq_ui::help::key_of("\t", false).unwrap());
    push();
    assert_eq!(win.global::<HelpData>().get_page(), 1);
    for (k, name) in ["keyboard", "mouse", "pad", "wheel", "stick"].iter().enumerate() {
        help.borrow_mut().set_device(Device::ALL[k]);
        push();
        shot(&mw, &out.join(format!("2_commands_{name}.png")));
    }
    assert_eq!(help.borrow_mut().key(pad_key("rb").unwrap()), Outcome::Handled);
    push();
    assert_eq!(win.global::<HelpData>().get_page(), 2);
    help.borrow_mut().key(pad_key("down").unwrap());
    help.borrow_mut().key(pad_key("a").unwrap());
    push();
    shot(&mw, &out.join("3_tree.png"));
    win.global::<HelpData>().invoke_clicked("row".into(), 0);
    assert_eq!(help.borrow().view().cursor, 0);
    win.global::<HelpData>().invoke_clicked("page".into(), 0);
    assert_eq!(help.borrow().view().page, 0);
    help.borrow_mut().click(Click::Page(2));
    for k in ["/", "e", "d", "g", "e"] {
        help.borrow_mut().key(HelpKey::Char(k.chars().next().unwrap()));
    }
    push();
    shot(&mw, &out.join("4_search.png"));
    assert!(help.borrow().view().rows[0].title.ends_with("The board > The edge"));
    win.global::<HelpData>().invoke_clicked("close".into(), 0);
    assert!(!help.borrow().open);
    assert_eq!(made.get(), windows_before, "the help opens no window of its own");
}
