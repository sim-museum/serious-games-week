// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use biq_ui::{headless, Ctl, MainWindow, C_ABOUT};
use slint::platform::{Key, WindowEvent};
use slint::{ComponentHandle, Model};

fn check(ok: bool, what: &str, fails: &mut Vec<String>) {
    println!("{} {}", if ok { "ok  " } else { "FAIL" }, what);
    if !ok {
        fails.push(what.to_string());
    }
}

fn main() {
    biq_ui::testenv::isolate();
    let size = (1400u32, 860u32);
    let adapter = headless::install(size.0, size.1);
    let win = MainWindow::new().expect("window");
    win.show().expect("show");
    win.window().dispatch_event(WindowEvent::WindowActiveChanged(true));
    let ctl = Ctl::new(&win, Err("no data folder in this test".into()), 1);
    let mut fails = vec![];

    let about_src = std::fs::read_to_string(format!("{}/about.slint", biq_ui::shared_ui_dir())).unwrap_or_default();
    check(about_src.contains("AboutSlint {"), "iq_ui's about.slint holds the AboutSlint widget", &mut fails);
    let main_src = include_str!("../ui/main.slint");
    check(main_src.contains("import { AboutDialog } from \"about.slint\"") && main_src.contains("AboutDialog {"), "main.slint shows iq_ui's AboutDialog", &mut fails);

    let menus: Vec<_> = (0..win.get_menus().row_count()).map(|i| win.get_menus().row_data(i).unwrap()).collect();
    let help = menus.iter().find(|m| m.title.replace('&', "") == "Help");
    check(help.is_some(), "the menu bar has a Help menu", &mut fails);
    let about = help.and_then(|h| (0..h.items.row_count()).map(|i| h.items.row_data(i).unwrap()).find(|e| e.text.contains("About")));
    check(about.as_ref().map(|a| a.enabled && a.id as usize == C_ABOUT).unwrap_or(false), "Help lists About (enabled)", &mut fails);

    let before = {
        let p = std::env::temp_dir().join(format!("biq_about_before_{}.png", std::process::id()));
        headless::render_png(&adapter, size.0, size.1, &p).unwrap();
        std::fs::read(&p).unwrap_or_default()
    };
    check(!win.get_about_open(), "About is closed at the start", &mut fails);
    win.invoke_menu_activated(C_ABOUT as i32);
    check(win.get_about_open(), "the About command opens the dialog", &mut fails);
    check(win.get_about_text().contains("Bridge.") && win.get_about_text().contains("Slint"), "the About text names Bridge and the Slint licence", &mut fails);
    let p = std::env::temp_dir().join(format!("biq_about_after_{}.png", std::process::id()));
    headless::render_png(&adapter, size.0, size.1, &p).unwrap();
    let after = std::fs::read(&p).unwrap_or_default();
    check(after != before, "the screen changes when About opens (the dialog is drawn)", &mut fails);
    if let Ok(dir) = std::env::var("BIQ_TEST_SHOTS") {
        let _ = std::fs::create_dir_all(&dir);
        let _ = std::fs::copy(&p, std::path::Path::new(&dir).join("rust_5_about_test.png"));
    }
    headless::press(&win, &String::from(char::from(Key::Escape)));
    check(!win.get_about_open(), "Esc closes About", &mut fails);
    let _ = ctl;
    println!("{}", if fails.is_empty() { "ABOUT TEST PASSED" } else { "ABOUT TEST FAILED" });
    std::process::exit(if fails.is_empty() { 0 } else { 1 });
}
