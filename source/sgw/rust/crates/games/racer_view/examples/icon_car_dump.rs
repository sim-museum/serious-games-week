// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use std::io::Write;

fn main() {
    let a: Vec<String> = std::env::args().collect();
    let root = std::path::PathBuf::from(&a[1]);
    let out = std::path::PathBuf::from(&a[3]);
    std::fs::create_dir_all(&out).unwrap();
    let cache = racer_view::cars::cache_dir();
    let e = racer_view::cars::entrants_in(&root, &cache, &a[2], 0).unwrap();
    let m = racer_view::cars::load_car(&root, &cache, &e.you).unwrap();
    eprintln!("car {} body {} driver {} wheels {}", m.name, m.body.len(), m.driver.len(), m.wheels.len());
    let mut f = std::io::BufWriter::new(std::fs::File::create(out.join("car.tri")).unwrap());
    let mut texs: Vec<String> = Vec::new();
    let mut emit = |p: &racer_view::meshbuild::Part, off: [f32; 3], tint: Option<[f32; 3]>, f: &mut std::io::BufWriter<std::fs::File>| {
        let has = !p.tex.is_empty() && m.textures.texture(&p.tex).is_some();
        if has && !texs.contains(&p.tex) { texs.push(p.tex.clone()); }
        let tn = if has { p.tex.as_str() } else { "-" };
        for i in 0..p.pos.len() {
            let v = p.pos[i];
            let c = if has { [1.0; 3] } else { tint.unwrap_or(p.col[i]) };
            writeln!(f, "{tn} {} {} {} {} {} {} {} {}", v[0] + off[0], v[1] + off[1], v[2] + off[2], p.uv[i][0], p.uv[i][1], c[0], c[1], c[2]).unwrap();
        }
    };
    for p in m.body.iter().chain(m.driver.iter()) { emit(p, m.body_off, None, &mut f); }
    let mut wf = std::fs::File::create(out.join("wheels.txt")).unwrap();
    for (wx, wz, front, r, hw) in m.wheelspec { writeln!(wf, "{wx} {r} {wz} {r} {hw} {}", front as u8).unwrap(); }
    for (wk, (wx, wz, _front, r, hw)) in m.wheelspec.into_iter().enumerate() {
        let parts: Vec<racer_view::meshbuild::Part> = if m.wheels.get(wk).map_or(true, |w| w.is_empty()) {
            let (pos, nrm, col) = racer_view::cars::wheel_mesh(r, hw);
            vec![racer_view::meshbuild::Part { tex: String::new(), uv: vec![[0.0, 0.0]; pos.len()], col, pos, nrm, ..Default::default() }]
        } else { m.wheels[wk].clone() };
        for p in &parts { emit(p, [wx, r, wz], Some(racer_view::cars::wheel_tint(&m.name)), &mut f); }
    }
    drop(f);
    for t in texs {
        let r = m.textures.texture(&t).unwrap();
        let mut g = std::fs::File::create(out.join(format!("{t}.rgba"))).unwrap();
        g.write_all(&r.w.to_le_bytes()).unwrap();
        g.write_all(&r.h.to_le_bytes()).unwrap();
        g.write_all(&r.px).unwrap();
    }
}
