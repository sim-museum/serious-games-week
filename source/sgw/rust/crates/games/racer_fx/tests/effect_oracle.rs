// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
mod common;
use common::*;
use racer_fx::ffbdev::*;

fn hex(b: &[u8]) -> String { b.iter().map(|x| format!("{x:02x}")).collect() }

#[test]
fn stream_matches_julia() {
    let p = out_dir().join("effect.ref");
    if !p.exists() { eprintln!("SKIP: no {}", p.display()); return; }
    let want = std::fs::read_to_string(&p).unwrap();
    let mut lines: Vec<String> = vec![];
    let mut d = FfbDevice::open(RecordSink::default(), true).unwrap();
    for f in [0.0, 1.0, -1.0, 0.5, -0.123456789, 1.5, -2.0, 1e-5, 0.99999999, 32000.0 / 32767.0, -32000.0 / 32767.0, 0.3333333333333333, -0.7071067811865476] { d.set_force(f); }
    d.play_again(); d.set_gain(65535); d.set_gain(70000); d.set_gain(-5);
    let n_up_before_cond = d.sink.ops.iter().filter(|o| matches!(o, Op::Upload(_))).count();
    for o in &d.sink.ops { if let Op::Upload(b) = o { lines.push(format!("U {}", hex(b))); } }
    assert_eq!(n_up_before_cond, 14);
    lines.push(format!("U {}", hex(&condition_effect(FF_DAMPER, 0.75))));
    lines.push(format!("U {}", hex(&condition_effect(FF_INERTIA, 0.2))));
    lines.push(format!("U {}", hex(&condition_effect(FF_SPRING, 1.5))));
    let a = xply_conditions("classic", None, true); let b = xply_conditions("0.4", Some(0.1), false);
    lines.push(format!("X {} {}", a.0, a.1)); lines.push(format!("X {} {}", b.0, b.1));
    let mut ev: Vec<String> = d.sink.ops.iter().filter_map(|o| if let Op::Event(b) = o { Some(format!("E {}", hex(b))) } else { None }).collect();
    let mut stop = [0u8; 24]; stop[16] = 0x15; stop[18] = d.id as u8; ev.push(format!("E {}", hex(&stop)));
    lines.extend(ev);
    let got = lines.join("\n") + "\n";
    assert_eq!(got, want, "the recorded effect stream differs from Julia's");
    d.close();
    assert!(matches!(d.sink.ops.last(), Some(Op::Close)));
}

#[test]
fn capability_mask_parses() {
    assert!(cap_bit("40000 0", 82));
    assert!(!cap_bit("0 40000", 82));
    assert!(!cap_bit("", 82));
}
