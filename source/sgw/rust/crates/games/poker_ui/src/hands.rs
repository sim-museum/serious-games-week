// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
pub use poker::hand_text::{made_name, start_name};

pub fn g(x: f64) -> String {
    if x == x.trunc() {
        return format!("{}", x as i64);
    }
    let s = format!("{:.5}", x);
    let s = s.trim_end_matches('0').trim_end_matches('.');
    s.to_string()
}

pub fn round0(x: f64) -> i64 {
    let f = x.floor();
    let d = x - f;
    if (d - 0.5).abs() < 1e-9 {
        if (f as i64) % 2 == 0 { f as i64 } else { f as i64 + 1 }
    } else {
        x.round() as i64
    }
}

