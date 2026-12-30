// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
fn main() {
    println!("cargo:rustc-env=SLINT_EMIT_DEBUG_INFO=1");
    println!("cargo:rerun-if-changed=build.rs");
}
