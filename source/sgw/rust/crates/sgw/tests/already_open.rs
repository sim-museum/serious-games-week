// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use std::cell::RefCell;
use std::io;
use std::os::unix::fs::PermissionsExt;
use std::rc::Rc;

use iq_sgwplay::seats::{Plan, default_plan};
use sgw::week::{Child, LaunchCmd, Spawner, Started, Week};

struct FakeChild(Rc<RefCell<bool>>);
impl Child for FakeChild {
    fn running(&mut self) -> bool { *self.0.borrow() }
}

#[derive(Clone, Default)]
struct Fake { n: Rc<RefCell<usize>>, alive: Rc<RefCell<bool>> }
impl Spawner for Fake {
    fn spawn(&self, _cmd: &LaunchCmd) -> io::Result<Box<dyn Child>> {
        *self.n.borrow_mut() += 1;
        *self.alive.borrow_mut() = true;
        Ok(Box::new(FakeChild(self.alive.clone())))
    }
}

#[test]
fn a_join_start_over_a_game_left_open_says_so() {
    let root = std::env::temp_dir().join(format!("sgw_already_open_{}", std::process::id()));
    let bin = root.join("rust/target/release");
    std::fs::create_dir_all(&bin).unwrap();
    let exe = bin.join("racer_launcher");
    std::fs::write(&exe, "#!/bin/sh\n").unwrap();
    std::fs::set_permissions(&exe, std::fs::Permissions::from_mode(0o755)).unwrap();
    let fake = Fake::default();
    let mut w = Week::new(Box::new(fake.clone()), bin.join("sgw"), Some(root.clone()));
    let day = sgw::week::WEEK.iter().position(|d| d.code == "SAT").unwrap();
    let single: Plan = default_plan(&iq_sgwplay::seats::Rules::new("racer", "Sim Racing", &["Car 1", "Car 2"], 47700));
    assert_eq!(w.start_with(day, Some(&single)), Started::Yes);
    assert_eq!(w.start_with(day, Some(&single)), Started::AlreadyRunning, "the same plan again");
    assert_eq!(w.start_with(day, None), Started::AlreadyRunning);
    let mut join = single.clone();
    join.mode = "join".into();
    join.address = "192.168.1.20:47700".into();
    match w.start_with(day, Some(&join)) {
        Started::Failed(e) => assert!(e.contains("already open") && e.contains("close it"), "{e}"),
        r => panic!("a join over an open game: {r:?}"),
    }
    assert_eq!(*fake.n.borrow(), 1, "nothing more was started");
    *fake.alive.borrow_mut() = false;
    assert_eq!(w.start_with(day, Some(&join)), Started::Yes, "once closed, the join starts");
    let _ = std::fs::remove_dir_all(&root);
}
