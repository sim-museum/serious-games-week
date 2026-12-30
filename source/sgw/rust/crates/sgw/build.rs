// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
include!("ui/art/icon/win_icon.rs");

fn main() {
    let cfg = slint_build::CompilerConfiguration::new().with_debug_info(true).with_include_paths(vec![std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../iq_ui/ui")]);
    slint_build::compile_with_config("ui/menu.slint", cfg).expect("slint");
    win_icon();
}
