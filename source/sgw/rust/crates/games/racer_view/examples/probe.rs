// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use racer_data::parse3do::*;
fn main() {
    let a: Vec<String> = std::env::args().collect();
    let root = std::path::PathBuf::from(&a[1]);
    let cache = racer_view::cars::cache_dir();
    let view = racer_data::carset::folder_view(&root.join("cars").join(&a[2]), &cache).unwrap();
    for m in &a[3..] {
        let rd = std::fs::read_dir(&view).unwrap();
        let want = format!("{m}.3do");
        let Some(p) = rd.flatten().map(|e| e.path()).find(|p| p.file_name().unwrap().to_string_lossy().to_lowercase() == want) else { println!("{m}: none"); continue };
        let r = parse_3do(&p, &ParseOpts::default()).unwrap();
        let mut tex: std::collections::BTreeMap<String, usize> = Default::default();
        let (mut lo, mut hi) = ([f32::MAX; 3], [f32::MIN; 3]);
        for t in &r.mesh.tris { *tex.entry(t.tex.clone()).or_default() += 1; for q in &t.p { for k in 0..3 { lo[k] = lo[k].min(q[k]); hi[k] = hi[k].max(q[k]); } } }
        println!("{m}: {} tris, tex {:?}, bbox {:?} .. {:?}", r.mesh.tris.len(), tex, lo, hi);
        if let Ok(want) = std::env::var("PROBE_TEX") { for t in r.mesh.tris.iter().filter(|t| t.tex.eq_ignore_ascii_case(&want)) { println!("  {:?}", t.p); } }
    }
}
