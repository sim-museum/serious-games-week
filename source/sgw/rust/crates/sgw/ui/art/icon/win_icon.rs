// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
#[allow(dead_code)]
fn win_icon() {
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let icon = ["../sgw/ui/art/icon", "../../sgw/ui/art/icon", "ui/art/icon"].iter().map(|p| dir.join(p)).find(|p| p.join("sgw.rc").is_file());
    let Some(icon) = icon else { panic!("sgw/ui/art/icon/sgw.rc not found from {}", dir.display()) };
    println!("cargo:rerun-if-changed={}", icon.join("sgw.rc").display());
    println!("cargo:rerun-if-changed={}", icon.join("SeriousGamesWeek.ico").display());
    println!("cargo:rerun-if-env-changed=WINDRES");
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("windows") {
        return;
    }
    let out = std::path::PathBuf::from(std::env::var("OUT_DIR").expect("OUT_DIR")).join("sgw_icon.o");
    let windres = std::env::var("WINDRES").unwrap_or_else(|_| "x86_64-w64-mingw32-windres".into());
    let st = std::process::Command::new(&windres)
        .arg("--input")
        .arg(icon.join("sgw.rc"))
        .arg("--output-format=coff")
        .arg("--include-dir")
        .arg(&icon)
        .arg("--output")
        .arg(&out)
        .status()
        .unwrap_or_else(|e| panic!("{windres}: {e} (MinGW-w64: apt install mingw-w64, or set WINDRES)"));
    assert!(st.success(), "{windres} failed on sgw.rc");
    println!("cargo:rustc-link-arg-bins={}", out.display());
}
