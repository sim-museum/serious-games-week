// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use racer_view::meshbuild::Part;
fn show(what: &str, ps: &[Part], tx: &racer_view::folder::Folder) {
    for (i, p) in ps.iter().enumerate() {
        let (mut lo, mut hi) = ([f32::MAX; 3], [f32::MIN; 3]);
        for v in &p.pos { for k in 0..3 { lo[k] = lo[k].min(v[k]); hi[k] = hi[k].max(v[k]); } }
        let t = tx.texture(&p.tex);
        let (cut, mean) = t.as_ref().map_or((0.0, [0.0; 3]), |t| {
            let n = (t.px.len() / 4).max(1) as f32;
            let cut = t.px.chunks_exact(4).filter(|c| c[3] < 128).count() as f32 / n;
            let mut m = [0.0f32; 3]; for c in t.px.chunks_exact(4) { for k in 0..3 { m[k] += c[k] as f32 / 255.0; } } (cut, m.map(|x| x / n))
        });
        let c = p.col.first().copied().unwrap_or([0.0; 3]);
        let (mut n, mut lo_a, mut mid) = (0usize, 0usize, 0usize);
        if let Some(t) = t.as_ref() { for tri in p.uv.chunks_exact(3) { for i in 0..=4 { for j in 0..=(4 - i) {
            let (a, b) = (i as f32 / 4.0, j as f32 / 4.0); let u = tri[0][0] * (1.0 - a - b) + tri[1][0] * a + tri[2][0] * b; let v = tri[0][1] * (1.0 - a - b) + tri[1][1] * a + tri[2][1] * b;
            let (x, y) = (((u.rem_euclid(1.0)) * t.w as f32) as u32 % t.w, ((v.rem_euclid(1.0)) * t.h as f32) as u32 % t.h);
            let al = t.px[(4 * (y * t.w + x) + 3) as usize]; n += 1; if al < 40 { lo_a += 1 } else if al < 215 { mid += 1 } } } } }
        let (fa, fm) = if n > 0 { (lo_a as f32 / n as f32, mid as f32 / n as f32) } else { (0.0, 0.0) };
        println!("{what:7} {i:3} tex {:10} tris {:4} x {:5.2}..{:5.2} y {:5.2}..{:5.2} z {:5.2}..{:5.2} cut {:.2} used clear {:.2} mid {:.2} texmean {:.2},{:.2},{:.2} col {:.2},{:.2},{:.2}", p.tex, p.pos.len() / 3, lo[0], hi[0], lo[1], hi[1], lo[2], hi[2], cut, fa, fm, mean[0], mean[1], mean[2], c[0], c[1], c[2]);
    }
}
fn main() {
    let a: Vec<String> = std::env::args().collect();
    let root = std::path::PathBuf::from(&a[1]);
    let cache = racer_view::cars::cache_dir();
    let e = racer_view::cars::entrants_in(&root, &cache, &a[2], 0).unwrap();
    let m = racer_view::cars::load_car(&root, &cache, &e.you).unwrap();
    let lot = racer_view::cars::load_car(&root, &cache, &racer_view::cars::YOU).unwrap();
    let t = racer_view::view::team_for(&root, &cache, &e.you, Some(&m), &lot).expect("team");
    println!("team {} seat {:?} view {:?}", t.name, t.seat, t.view);
    let i = &t.interior;
    show("dash", &i.dash, &t.textures); show("gauges", &i.gauges, &t.textures); show("steer", &i.steer, &t.textures); show("hands", &i.hands, &t.textures);
    show("mirrors", &i.mirrors, &t.textures); show("screens", &t.screens, &t.textures); show("visor", &t.visor, &t.textures);
    let sl: Vec<Part> = i.sleeves.iter().map(|s| s.part.clone()).collect(); show("sleeves", &sl, &t.textures);
    if let Some(sh) = &i.shifter { show("lever", &sh.parts, &t.textures); }
    println!("sw_center {:?} axis {:?} glass {}", i.sw_center, i.sw_axis, i.glass_tex);
    if let Some(want) = a.get(3) {
        for p in i.dash.iter().chain(&i.gauges).chain(&i.mirrors).chain(&t.screens).filter(|p| &p.tex == want) {
            for (k, (v, uv)) in p.pos.iter().zip(&p.uv).enumerate() { println!("  v{k:3} {:6.3} {:6.3} {:6.3}  uv {:5.3} {:5.3}", v[0], v[1], v[2], uv[0], uv[1]); }
        }
        if let (Some(tx), Some(out)) = (t.textures.texture(want), a.get(4)) {
            let mut b = format!("P6\n{} {}\n255\n", tx.w, tx.h * 2).into_bytes();
            for c in tx.px.chunks_exact(4) { b.extend_from_slice(&c[..3]); }
            for c in tx.px.chunks_exact(4) { b.extend_from_slice(&[c[3], c[3], c[3]]); }
            std::fs::write(out, b).unwrap();
        }
    }
}
