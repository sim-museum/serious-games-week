// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use poker::textmode::TextMode;
use std::io::Cursor;

#[test]
fn text_sessions_match_python() {
    unsafe { std::env::set_var("POKERIQ_FAKE_NOW", "20260102_030405") };
    let base = format!("{}/../../../tools/poker/text/corpus", env!("CARGO_MANIFEST_DIR"));
    let mut names: Vec<String> = std::fs::read_dir(&base)
        .unwrap()
        .filter_map(|e| e.ok())
        .map(|e| e.file_name().to_string_lossy().into_owned())
        .filter(|n| n.ends_with(".in"))
        .map(|n| n[..n.len() - 3].to_string())
        .collect();
    names.sort();
    assert!(names.len() >= 30, "corpus too small");
    let (mut bad, mut bytes) = (0usize, 0usize);
    for name in &names {
        let rd = |ext: &str| std::fs::read(format!("{base}/{name}.{ext}")).unwrap();
        let input = rd("in");
        let args = String::from_utf8(rd("args")).unwrap();
        let mut it = args.split_whitespace();
        let seed: u128 = it.next().unwrap().parse().unwrap();
        let flags = it.next().unwrap_or("-");
        let want_out = String::from_utf8(rd("out")).unwrap();
        let want_log = String::from_utf8(rd("log")).unwrap();
        let dir = std::env::temp_dir().join(format!("piq_text_test_{}_{name}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let mut out: Vec<u8> = vec![];
        {
            let mut g = TextMode::new(
                seed,
                flags.contains('g'),
                flags.contains('t'),
                flags.contains('m'),
                Cursor::new(input),
                &mut out,
                &dir,
                false,
            );
            g.run();
        }
        let got_out = String::from_utf8(out).unwrap().replace(dir.to_str().unwrap(), "@DIR@");
        let log_path = dir.join("poker_log_20260102_030405.txt");
        let got_log = std::fs::read_to_string(&log_path).unwrap_or_default();
        let _ = std::fs::remove_dir_all(&dir);
        bytes += got_out.len() + got_log.len();
        if got_out != want_out || got_log != want_log {
            bad += 1;
            eprintln!("MISMATCH session {name} (seed {seed} flags {flags}): out_equal={} log_equal={}", got_out == want_out, got_log == want_log);
            for (what, a, b) in [("out", &got_out, &want_out), ("log", &got_log, &want_log)] {
                if a != b {
                    let (la, lb): (Vec<&str>, Vec<&str>) = (a.lines().collect(), b.lines().collect());
                    for k in 0..la.len().max(lb.len()) {
                        if la.get(k) != lb.get(k) {
                            eprintln!(" {what} line {k}:\n  rust: {:?}\n  py:   {:?}", la.get(k), lb.get(k));
                            break;
                        }
                    }
                }
            }
        }
    }
    eprintln!("text sessions compared: {} ({} bytes of stdout+log), mismatching: {bad}", names.len(), bytes);
    assert_eq!(bad, 0);
}
