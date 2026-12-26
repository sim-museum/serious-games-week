// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use go::sgf::{parse_sgf, set_python_header, written_by_us, APP_NAME};

#[test]
fn saved_games_name_this_program() {
    let t = parse_sgf("(;GM[1]SZ[19];B[pd];W[dp])").unwrap();
    let ours = t.to_sgf().unwrap();
    assert!(ours.contains(&format!("AP[{APP_NAME}:{}]", env!("CARGO_PKG_VERSION"))), "{ours}");
    assert!(!ours.contains("KaTrain") && !ours.contains("Week 2"), "{ours}");
    set_python_header(true);
    let py = t.to_sgf().unwrap();
    set_python_header(false);
    assert!(py.contains("AP[KaTrain:1.20.0]"), "{py}");
    assert!(written_by_us("KaTrain:1.20.0") && written_by_us("Serious Games Week 2 Go:0.1.0") && written_by_us("Serious Games Week Go:0.1.0")
        && !written_by_us("OtherProgram:3"));
}
