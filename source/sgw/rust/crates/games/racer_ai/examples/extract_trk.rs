// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
fn main() {
    let a: Vec<String> = std::env::args().collect();
    let d = racer_data::dat::parse_dat(std::path::Path::new(&a[1]), false).unwrap();
    let b = d.file(a[2].as_bytes()).unwrap(); std::fs::write(&a[3], b).unwrap(); println!("{} bytes", b.len());
}
