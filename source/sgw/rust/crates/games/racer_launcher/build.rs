// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
include!("../../sgw/ui/art/icon/win_icon.rs");

use slint_build::{CompilerConfiguration, EmbedResourcesKind};

fn main() {
    let iq = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../iq_ui/ui");
    let lobby = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../iq_lobby/ui").canonicalize().expect("crates/iq_lobby/ui");
    let cfg = CompilerConfiguration::new().with_debug_info(true).with_include_paths(vec![iq, lobby]).embed_resources(EmbedResourcesKind::EmbedFiles);
    slint_build::compile_with_config("ui/main.slint", cfg).expect("slint compile");
    println!("cargo:rerun-if-changed=ui");
    println!("cargo:rerun-if-changed=../../iq_lobby/ui");
    win_icon();
}
