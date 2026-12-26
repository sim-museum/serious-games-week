// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
fn main() {
    let a: Vec<String> = std::env::args().collect();
    let f = racer_view::folder::Folder::open(std::path::Path::new(&a[1])).expect("folder");
    if a[2] == "--scan" {
        let mut names: Vec<String> = f.names().filter(|n| n.ends_with(".mip")).cloned().collect(); names.sort();
        for n in names { let s = n.trim_end_matches(".mip"); if let Some(t) = f.texture(s) {
            let k = (t.px.len() / 4).max(1) as f64; let mut m = [0f64; 3];
            for c in t.px.chunks_exact(4) { for i in 0..3 { m[i] += c[i] as f64; } }
            println!("{s} {}x{} {:.0} {:.0} {:.0}", t.w, t.h, m[0] / k, m[1] / k, m[2] / k);
        } }
        return;
    }
    let t = f.texture(&a[2]).expect("texture");
    let mut b = format!("P6\n{} {}\n255\n", t.w, t.h).into_bytes();
    for c in t.px.chunks_exact(4) { b.extend_from_slice(&c[..3]); }
    std::fs::write(&a[3], b).unwrap();
}
