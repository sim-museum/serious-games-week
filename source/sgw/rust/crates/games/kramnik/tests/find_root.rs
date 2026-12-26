// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use kramnik::personalities::Roots;

#[test]
fn finds_engine_files_in_the_three_layouts() {
    let base = std::env::temp_dir().join(format!("kr-root-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&base);
    for (case, sub) in [("a", ""), ("b", "kramnikChess"), ("c", "WED/kramnikChess")] {
        let top = base.join(case);
        let root = if sub.is_empty() { top.clone() } else { top.join(sub) };
        std::fs::create_dir_all(root.join("engine")).unwrap();
        std::fs::write(root.join("engine").join("kramnik.ini"), "").unwrap();
        let deep = top.join("usr/bin/deeper");
        std::fs::create_dir_all(&deep).unwrap();
        assert_eq!(Roots::find_from(&[deep.join("app")]), Some(root));
    }
    let empty = base.join("none/x");
    std::fs::create_dir_all(&empty).unwrap();
    assert_eq!(Roots::find_from(&[empty]).filter(|p| p.starts_with(&base)), None);
}
