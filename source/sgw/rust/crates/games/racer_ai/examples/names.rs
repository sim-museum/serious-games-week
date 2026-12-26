// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
fn main() {
    let a: Vec<String> = std::env::args().collect();
    let f = racer_sim::trace::read(std::path::Path::new(&a[1])).unwrap();
    println!("{} frames", f.len());
    let fr = &f[0];
    for (n, v) in fr.names.iter().zip(&fr.vals) { if !n.starts_with("dec") { println!("{n} {v}"); } }
}
