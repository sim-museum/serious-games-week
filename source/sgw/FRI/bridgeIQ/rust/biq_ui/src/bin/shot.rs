// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use biq_ui::{headless, paths, Ctl, MainWindow, C_ABOUT};
use slint::ComponentHandle;
use std::time::Duration;

fn main() {
    let a: Vec<String> = std::env::args().collect();
    let dir = std::path::PathBuf::from(a.get(1).cloned().unwrap_or_else(|| "shots".into()));
    let board = a.get(2).and_then(|b| b.parse::<i64>().ok()).unwrap_or(3);
    let w = a.get(3).and_then(|b| b.parse::<u32>().ok()).unwrap_or(1800);
    let h = a.get(4).and_then(|b| b.parse::<u32>().ok()).unwrap_or(1000);
    let size = (w, h);
    paths::setup_package_env();
    unsafe {
        if std::env::var_os("BIQ_LOG_DIR").is_none() {
            std::env::set_var("BIQ_LOG_DIR", dir.join("log"));
        }
    }
    let adapter = headless::install(size.0, size.1);
    let win = MainWindow::new().expect("window");
    win.show().expect("show");
    let ctl = Ctl::new(&win, paths::find_env(), board);
    let r = headless::play_board_as_south(&win, &ctl, adapter.clone(), size, Some(dir.clone()), Duration::from_secs(1800));
    println!("{r:#?}");
    ctl.run_command(C_ABOUT);
    match headless::render_png(&adapter, size.0, size.1, &dir.join("rust_5_about.png")) {
        Ok(()) => println!("saved about"),
        Err(e) => println!("about shot failed: {e}"),
    }
    biq_core::game::exit_clean(if r.finished { 0 } else { 1 });
}
