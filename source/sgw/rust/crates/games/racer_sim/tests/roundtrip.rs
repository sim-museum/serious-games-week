// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use racer_sim::{trace, world::World};

#[test]
fn every_traced_frame_round_trips() {
    let p = std::env::var("RACER_TRACE").unwrap_or_else(|_| "/home/user/sgw/out/trace1.bin".into());
    let path = std::path::Path::new(&p);
    if !path.exists() { eprintln!("no trace at {p}: skipped"); return; }
    let frames = trace::read(path).unwrap();
    assert!(!frames.is_empty());
    for (k, f) in frames.iter().enumerate() {
        let w = World::from_frame(f).unwrap_or_else(|e| panic!("frame {k}: {e}"));
        let back = w.flatten(&f.syms);
        let names: Vec<&str> = back.iter().map(|(n, _)| n.as_str()).collect();
        let want: Vec<&str> = f.names.iter().map(|s| s.as_str()).collect();
        assert_eq!(names, want, "frame {k}: the names differ");
        for ((n, v), w0) in back.iter().zip(&f.vals) {
            assert!(v.to_bits() == w0.to_bits() || (v.is_nan() && w0.is_nan()), "frame {k}: {n} = {v}, traced {w0}");
        }
    }
    eprintln!("{} frames round-trip ({} values in the last)", frames.len(), frames.last().unwrap().vals.len());
}
