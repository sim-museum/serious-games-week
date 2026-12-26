// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::rc::Rc;

use racer_launcher::model::{Drive, World};
use racer_launcher::qsettings::Store;
use racer_launcher::shot;
use racer_launcher::ui::{App, DriveState, TEXT_SIZE_ENV};
use slint::ComponentHandle;

#[test]
fn the_race_is_started_at_the_launchers_text_size() {
    let tmp = std::env::temp_dir().join(format!("racer_text_size_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&tmp);
    std::fs::create_dir_all(tmp.join("data")).unwrap();
    std::fs::create_dir_all(tmp.join("sgw")).unwrap();
    std::fs::write(tmp.join("sgw/text_size_racer"), "1.25\n").unwrap();
    unsafe {
        std::env::set_var("HOME", &tmp);
        std::env::set_var("XDG_CONFIG_HOME", &tmp);
        std::env::set_var("SIM_RACING_DIR", tmp.join("sr"));
        std::env::set_var("SGW_LOG_DIR", tmp.join("logs"));
        std::env::set_var("JM_TELEMETRY_PORT", "0");
    }
    let _win = shot::install(1100, 760);
    let world = World::default();
    let d = Drive::load(Store::default(), &world);
    let base: BTreeMap<String, String> = [("SGW_ROOT", tmp.join("root")), ("RACER_DATA", tmp.join("data")), ("SGW_RACER_BIN", std::path::PathBuf::from("/bin/true")), ("HOME", tmp.clone())]
        .into_iter().map(|(k, v)| (k.to_string(), v.to_string_lossy().into_owned())).collect();
    let seen: Rc<RefCell<Vec<Option<String>>>> = Rc::new(RefCell::new(Vec::new()));
    let s2 = seen.clone();
    let spawn: racer_launcher::ui::Spawn = Box::new(move |spec| {
        s2.borrow_mut().push(spec.env.get(TEXT_SIZE_ENV).cloned());
        Ok(None)
    });
    let app = App::new(d, world, base, tmp.clone(), None, spawn);
    assert!((app.state.borrow().text_size() - 1.25).abs() < 1e-6, "the saved size is loaded");
    app.win.global::<DriveState>().invoke_start();
    assert_eq!(seen.borrow().last().cloned().flatten().as_deref(), Some("1.25"), "{}", app.state.borrow().status);
    app.win.invoke_text_size(-1);
    app.win.invoke_text_size(-1);
    app.win.global::<DriveState>().invoke_start();
    assert_eq!(seen.borrow().last().cloned().flatten().as_deref(), Some("1"));
    assert_eq!(seen.borrow().len(), 2, "one racer per Start");
    let _ = std::fs::remove_dir_all(&tmp);
}
