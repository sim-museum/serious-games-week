// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use serde_json::Value;

#[test]
fn replay_matches_python() {
    let dir = format!("{}/../../../tools/poker/replay_corpus", env!("CARGO_MANIFEST_DIR"));
    let cases: Value = serde_json::from_str(&std::fs::read_to_string(format!("{dir}/expected.json")).unwrap()).unwrap();
    let (mut n, mut bad, mut files) = (0, 0, std::collections::BTreeSet::new());
    for c in cases.as_array().unwrap() {
        let file = c["file"].as_str().unwrap();
        let path = if c["relative"].as_bool().unwrap_or(false) { file.to_string() } else { format!("{dir}/{file}") };
        let cmds: Vec<String> = c["cmds"].as_array().unwrap().iter().map(|x| x.as_str().unwrap().to_string()).collect();
        let got = poker::replay::replay_log_file(&path, &cmds);
        n += 1;
        files.insert(file.to_string());
        let want = c["out"].as_str().unwrap();
        if got != want {
            bad += 1;
            if bad <= 3 {
                let at = got.bytes().zip(want.bytes()).position(|(a, b)| a != b).unwrap_or(got.len().min(want.len()));
                eprintln!(
                    "MISMATCH {file} {:?}: first difference at byte {at}\n py ...{:?}\n rs ...{:?}",
                    cmds,
                    String::from_utf8_lossy(&want.as_bytes()[at.saturating_sub(40)..(at + 60).min(want.len())]),
                    String::from_utf8_lossy(&got.as_bytes()[at.saturating_sub(40)..(at + 60).min(got.len())])
                );
            }
        }
    }
    eprintln!("replay cases {n} over {} files, mismatches {bad}", files.len());
    assert_eq!(bad, 0);
}
