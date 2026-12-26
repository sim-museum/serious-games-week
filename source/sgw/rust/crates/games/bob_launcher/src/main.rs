// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let env = |k: &str| std::env::var(k).ok();
    let exe = std::env::current_exe().ok();
    let launcher = bob::find_launcher(env("SGW_BOB_RUN").as_deref(), env("SGW_ROOT").as_deref(), exe.as_deref());
    std::process::exit(bob_launcher::run(launcher, &args));
}
