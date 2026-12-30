// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use std::path::PathBuf;

pub fn report_path() -> Option<PathBuf> {
    std::env::var_os("HOME").filter(|h| !h.is_empty()).map(|h| PathBuf::from(h).join("sgw").join("cameras.txt"))
}

pub fn run() -> i32 {
    let text = iq_vision::capture::report();
    print!("{text}");
    if let Some(f) = report_path() {
        if std::fs::create_dir_all(f.parent().unwrap()).and_then(|_| std::fs::write(&f, &text)).is_ok() {
            println!("(saved to {})", f.display());
        }
    }
    0
}
