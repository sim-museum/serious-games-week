// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
#![cfg_attr(windows, windows_subsystem = "windows")]
fn main() {
    iq_common::platform::init();
    let mut args: Vec<String> = std::env::args().skip(1).collect();
    iq_common::logs::take_verbose_flag(&mut args);
    iq_common::logs::start("bridge");
    iq_common::logs::exit(biq_ui::run());
}
