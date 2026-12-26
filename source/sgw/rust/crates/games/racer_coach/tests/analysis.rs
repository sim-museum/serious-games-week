// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use racer_coach::analysis::analyse;
use racer_coach::coach::{request, transcript, verdicts};

mod common;
use common::session;

#[test]
fn laps_corners_and_deltas() {
    let s = session(&[(40.0, false), (0.0, false), (80.0, false), (0.0, true)]);
    let a = analyse(&s);
    assert_eq!(a.laps.len(), 4, "laps from the line");
    assert!(!a.laps[3].comparable && !a.laps[3].reset_at.is_empty(), "lap 4 has a reset");
    assert_eq!(a.corners.len(), 2, "hairpin and kink: {:?}", a.corners.iter().map(|c| c.min_at).collect::<Vec<_>>());
    assert!((a.corners[0].min_at - 600.0).abs() < 15.0 && (a.corners[1].min_at - 1400.0).abs() < 15.0);
    let bi = a.best.unwrap();
    let hp = &a.corners[0];
    let lb = hp.laps[bi].lift_at.unwrap();
    assert!((lb - 470.0).abs() < 5.0, "best lift point {lb}");
    let l3 = hp.laps[2].lift_at.unwrap();
    assert!((lb - l3 - 80.0).abs() < 5.0, "lap 3 lifts 80 m earlier than the best lap: {l3} v {lb}");
    assert!(hp.laps[bi].max_brake > 0.5 && a.corners[1].laps[bi].max_brake < 0.05, "braked hairpin, lifted kink");
    let v = verdicts(&a);
    assert_eq!(v.clean_laps, 3);
    let t = transcript(&racer_coach::ld::Meta::default(), &a, &v);
    let r = request(&a, &v, t);
    let fc = r.questions.iter().find(|q| q.id == "focus_corner").expect("focus_corner asked");
    assert_eq!(fc.answer_schema["properties"]["corner"]["enum"], serde_json::json!([1, 2]));
}
