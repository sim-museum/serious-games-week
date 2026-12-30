// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use std::path::{Path, PathBuf};

pub fn candidates(exe: Option<&Path>, sgw_root: Option<&Path>, biq_env: Option<&Path>, home: Option<&Path>) -> Vec<PathBuf> {
    crate::spawn::candidates(bridge(), exe, sgw_root, biq_env, home)
}

fn bridge() -> &'static crate::spawn::Program {
    crate::spawn::program("bridge").expect("bridge is in spawn::PROGRAMS")
}

pub fn find_biq() -> Option<PathBuf> {
    crate::spawn::find(bridge())
}

pub fn run(args: &[String]) -> i32 {
    crate::spawn::run("bridge", args)
}

