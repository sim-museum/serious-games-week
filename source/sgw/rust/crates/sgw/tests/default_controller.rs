// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use std::cell::RefCell;
use std::io;
use std::path::PathBuf;
use std::rc::Rc;

use iq_sgwplay::pads::SharedPads;
use sgw::week::{Child, LaunchCmd, Spawner, Week, build_menu_with};
use slint::{ComponentHandle, Model};

struct FakeChild;
impl Child for FakeChild {
    fn running(&mut self) -> bool {
        false
    }
}

#[derive(Clone, Default)]
struct Fake(Rc<RefCell<Vec<LaunchCmd>>>);
impl Spawner for Fake {
    fn spawn(&self, cmd: &LaunchCmd) -> io::Result<Box<dyn Child>> {
        self.0.borrow_mut().push(cmd.clone());
        Ok(Box::new(FakeChild))
    }
}

#[test]
fn each_game_chooses_its_controller_first() {
    i_slint_backend_testing::init_no_event_loop();
    let home = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("sgw_default_controller_{}", std::process::id()));
    let root = home.join("suite");
    std::fs::create_dir_all(root.join("SUN")).unwrap();
    {
        use std::os::unix::fs::PermissionsExt;
        let p = root.join("SUN/bob-run.sh");
        std::fs::write(&p, "#!/bin/sh\n").unwrap();
        std::fs::set_permissions(&p, std::fs::Permissions::from_mode(0o755)).unwrap();
    }
    unsafe {
        iq_common::test_support::isolate_home(&home);
        std::env::set_var("XDG_CONFIG_HOME", home.join(".config"));
        std::env::set_var("SGW_SCREENS", "2");
        std::env::set_var("SGW_TAILSCALE_STATUS", "none");
    }
    let pads = SharedPads::new();
    let week = Week::new(Box::new(Fake::default()), PathBuf::from("/fake/path/sgw"), Some(root));
    let (menu, _t, ctl) = build_menu_with(week, Box::new(pads.clone()), false);
    menu.show().unwrap();
    let plug = |which: &[&str]| {
        for w in ["pad", "stick", "wheel"] {
            pads.unplug(sgw::shot_device(w).unwrap().0);
        }
        for w in which {
            let (id, desc) = sgw::shot_device(w).unwrap();
            pads.plug_desc(id, desc);
        }
        ctl.pump();
    };
    let solo = |day: usize| -> String {
        ctl.open(day);
        ctl.choice_pick(0);
        ctl.pump();
        assert!(menu.get_lobby_open() && menu.get_lobby_solo(), "day {day}: the Single player form");
        let who = menu.get_lobby().rows.row_data(0).unwrap().who.to_string();
        menu.invoke_lobby_cancel();
        who
    };
    let rows = |day: usize| -> Vec<String> {
        ctl.open_lobby(day);
        ctl.pump();
        menu.invoke_lobby_setup_act("join".into(), -1, 0, "".into());
        menu.invoke_lobby_setup_act("add-here".into(), -1, 0, "".into());
        let v: Vec<String> = menu.get_lobby_setup().rows.iter().map(|r| r.device.to_string()).collect();
        menu.invoke_lobby_cancel();
        v
    };
    let has = |who: &str, what: &str| who.contains(what);
    plug(&["pad", "stick", "wheel"]);
    for day in [0, 2, 3, 4] {
        assert_eq!(solo(day), "Keyboard and mouse", "day {day}");
        assert_eq!(rows(day)[0], "Keyboard", "day {day}");
    }
    assert!(has(&solo(1), "X-Box 360"), "{}", solo(1));
    let r = rows(1);
    assert!(has(&r[0], "X-Box 360") && r[1] == "Keyboard", "{r:?}");
    assert!(has(&solo(5), "Racing Wheel"), "{}", solo(5));
    let r = rows(5);
    assert!(has(&r[0], "Racing Wheel") && has(&r[1], "Extreme 3D"), "{r:?}");
    assert!(has(&solo(6), "Extreme 3D"), "{}", solo(6));
    plug(&["pad"]);
    assert_eq!(solo(5), "Keyboard and mouse");
    assert_eq!(solo(6), "Keyboard and mouse");
    plug(&["wheel"]);
    assert_eq!(solo(6), "Keyboard and mouse", "no wheel rule for the flight sim");
    plug(&[]);
    assert_eq!(solo(1), "Keyboard and mouse", "Ultimate without a pad");
}
