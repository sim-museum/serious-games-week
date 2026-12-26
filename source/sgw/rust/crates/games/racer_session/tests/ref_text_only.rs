// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use racer_session::{Session, SessionOpts};
use std::path::PathBuf;

#[test]
fn the_cars_build_from_the_two_reference_text_files() {
    let tracks = PathBuf::from(std::env::var("RACER_DATA_ROOT").unwrap_or_else(|_| "/home/user/sgw/SAT/jrpkg/data/gamedata/tracks".into()));
    let src = PathBuf::from(std::env::var("RACER_REF_SRC").unwrap_or_else(|_| "/home/user/sgw/SAT/racer/reference/reference logs/261010".into()));
    let glue = PathBuf::from(std::env::var("RACER_GLUE_DIR").unwrap_or_else(|_| "/home/user/sgw/SAT/racer/glue".into()));
    if !tracks.is_dir() || !src.is_dir() {
        eprintln!("SKIPPED: no game data at {} or no reference session at {}", tracks.display(), src.display());
        return;
    }
    let root = std::env::temp_dir().join(format!("racer_ref_text_{}", std::process::id()));
    let dst = root.join("reference").join("reference logs").join("261010");
    std::fs::create_dir_all(&dst).unwrap();
    let mut copied = 0;
    for e in std::fs::read_dir(&src).unwrap().flatten() {
        let n = e.file_name().to_string_lossy().to_string();
        if n.ends_with(".session.txt") || n.ends_with(".setup.txt") {
            std::fs::copy(e.path(), dst.join(&n)).unwrap();
            copied += 1;
        }
    }
    assert!(copied >= 2, "the reference session's two text files");
    assert!(std::fs::read_dir(&dst).unwrap().flatten().all(|e| !e.file_name().to_string_lossy().ends_with(".ld")), "no .ld in the store");

    let ring = racer_build::session::official_ring(&root.join("reference").join("reference logs")).expect("the official ring session is found");
    assert!(!ring.exists() && ring.with_extension("setup.txt").is_file());

    unsafe { std::env::set_var("RACER_BUILD_DATA", &root) };
    let s = Session::from_data(&tracks, &tracks, "monza", Some(&glue.join("monza.glue")), "Lotus", 6, SessionOpts::default()).expect("a session from the game data");
    assert!(s.build_report().used, "cars built from the game data: {}", s.build_report().note);
    std::fs::remove_dir_all(&root).ok();
}
