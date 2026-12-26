// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
fn main() {
    let a: Vec<String> = std::env::args().collect();
    let root = std::path::PathBuf::from(&a[1]);
    let m = racer_view::cars::load_car(&root, &racer_view::cars::cache_dir(), &racer_view::cars::YOU).unwrap();
    for (i, p) in m.body.iter().enumerate() {
        let (mut lo, mut hi) = ([f32::MAX; 3], [f32::MIN; 3]);
        for v in &p.pos { for k in 0..3 { lo[k] = lo[k].min(v[k]); hi[k] = hi[k].max(v[k]); } }
        let c = p.col.first().copied().unwrap_or([0.0; 3]);
        println!("{i:3} tex {:10} tris {:5} x {:5.2}..{:5.2} y {:5.2}..{:5.2} z {:5.2}..{:5.2} col0 {:.2},{:.2},{:.2}", p.tex, p.pos.len() / 3, lo[0], hi[0], lo[1], hi[1], lo[2], hi[2], c[0], c[1], c[2]);
    }
}
