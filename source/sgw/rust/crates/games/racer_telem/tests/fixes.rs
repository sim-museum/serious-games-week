// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use racer_telem::drive;
use racer_telem::ld::{self, LdChannel, LdData, LdFile, LdMeta};

#[test]
fn fastest_time_is_plain_by_default() {
    assert_eq!(drive::fastest_seconds_text(21.0), "21.000");
    assert_eq!(drive::fastest_seconds_text(0.017), "00.017");
    assert_eq!(drive::fastest_seconds_text(5.25), "05.250");
}

#[test]
fn long_text_is_cut_at_a_character_boundary_by_default() {
    let mut meta = LdMeta::default();
    meta.event = "Grand Prix de Montréal ".repeat(20);
    let ld = LdFile { meta, channels: vec![LdChannel::new("Speed", "km/h", 10, LdData::F32(vec![1.0, 2.0, 3.0]))] };
    let b = ld::write_ld_bytes(&ld).unwrap();
    let back = ld::read_ld_bytes(&b, "fix test").unwrap();
    assert!(!back.meta.event.contains('\u{FFFD}'), "invalid UTF-8 in the written text: {:?}", back.meta.event);
    assert!(ld.meta.event.starts_with(&back.meta.event) && !back.meta.event.is_empty());
}
