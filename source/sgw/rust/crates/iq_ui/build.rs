// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
fn main() {
    let cfg = slint_build::CompilerConfiguration::new().with_debug_info(true);
    slint_build::compile_with_config("ui/lib.slint", cfg).expect("slint compile");
}
