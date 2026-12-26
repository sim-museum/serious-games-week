// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use crate::folder::Folder;
use crate::meshbuild::{extract, Opts, Part};
use racer_data::parse3do::{parse_3do_bytes, ParseOpts};
use std::collections::HashMap;
use std::path::Path;
use std::rc::Rc;

pub fn track_dir(name: &str) -> &str {
    match name { "nurburgring" => "nurburg", "zandvoort" => "zandvort", "spa" => "spa67", n => n }
}

pub struct Placed {
    pub name: String,
    pub parts: Rc<Vec<Part>>,
    pub m: [[f32; 4]; 4],
    pub set: i32,
}

impl Placed {
    pub fn mat4(&self) -> bevy::math::Mat4 {
        let m = &self.m;
        bevy::math::Mat4::from_cols_array_2d(&[[m[0][0], m[1][0], m[2][0], m[3][0]], [m[0][1], m[1][1], m[2][1], m[3][1]], [m[0][2], m[1][2], m[2][2], m[3][2]], [m[0][3], m[1][3], m[2][3], m[3][3]]])
    }
}

pub struct TrackScene {
    pub folder: Folder,
    pub main: Vec<Part>,
    pub road: Vec<Part>,
    pub sec: Vec<Part>,
    pub objects: Vec<Placed>,
    pub sprites: Vec<racer_glue::placement::SpriteInst>,
    pub stats: String,
    pub lap: Option<racer_glue::lapwin::LapWin>,
    pub sprite_sets: Vec<i32>,
    pub bandtag: Option<HashMap<[i32; 3], i32>>,
}

pub fn load_track(data_root: &Path, name: &str, with_objects: bool) -> Result<TrackScene, String> {
    if crate::skidpad::is_skidpad(name) { return crate::skidpad::scene(data_root); }
    let dir = track_dir(name);
    let folder = Folder::open(&data_root.join("tracks").join(dir))?;
    let b = folder.file(&format!("{dir}.3do")).ok_or_else(|| format!("tracks/{dir}: no {dir}.3do"))?;
    let t0 = std::time::Instant::now();
    let parsed = parse_3do_bytes(&b, Path::new(&format!("{dir}.3do")), &ParseOpts::default())?;
    let mut bandtag = parsed.bandtag.clone();
    let mut lap = None;
    let mut nsec = 0usize;
    let mut secsrc: Vec<u32> = Vec::new();
    let mesh = if std::env::var_os("RACER_RAW_TRACK").is_some() { parsed.mesh } else {
        match racer_glue::build::curved_track_banded(&data_root.join("tracks"), dir, &parsed.mesh, parsed.band_groups.as_deref()) {
            Ok((m, line, bt, ns)) => { lap = racer_glue::lapwin::LapWin::new(name, line, &b); if bt.is_some() { bandtag = bt; } nsec = ns.len(); secsrc = ns; m }
            Err(e) => { eprintln!("racer_view: track {dir}: the rounded road is not available ({e}); drawing the raw mesh"); parsed.mesh }
        }
    };
    if let Some(l) = &lap { eprintln!("racer_view: lap window {} m (bins {} m, second leg within {} m), {} nodes over {:.0} m, view table {:?} (entries, segments)", l.window, l.bin, l.near, l.line.nodes(), l.len(), l.table_len()); }
    let mut main = extract(&mesh, &Opts { track: true, livery: dir.to_string(), ..Default::default() });
    if std::env::var("RV_HOLEFILL").map_or(true, |v| v != "0") {
        let t1 = std::time::Instant::now();
        let (fill, nq) = crate::holefill::holefill_parts(&main);
        eprintln!("racer_view: holefill {nq} ground quads in {} parts ({:.1} s)", fill.len(), t1.elapsed().as_secs_f64());
        main.extend(fill);
    }
    let (mut road, mut sec): (Vec<Part>, Vec<Part>) = (Vec::new(), Vec::new());
    if nsec > 0 && mesh.tris.len() >= nsec {
        let k = mesh.tris.len() - nsec;
        let sm = racer_data::parse3do::Mesh3do { tris: mesh.tris[k..].to_vec(), textures: mesh.textures.clone(), groups: mesh.groups.get(k..).map(|g| g.to_vec()).unwrap_or_default() };
        let key = sec_key;
        let keys: std::collections::HashSet<(String, [i64; 4])> = extract(&sm, &Opts { track: true, livery: dir.to_string(), ..Default::default() }).iter()
            .flat_map(|p| p.pos.chunks_exact(3).map(|t| (p.tex.clone(), key(t))).collect::<Vec<_>>()).collect();
        for p in &main {
            let (mut r, mut s) = (Part { tex: p.tex.clone(), ..Default::default() }, Part { tex: p.tex.clone(), ..Default::default() });
            for t in 0..p.pos.len() / 3 {
                let e = if keys.contains(&(p.tex.clone(), key(&p.pos[3 * t..3 * t + 3]))) { &mut s } else { &mut r };
                let i = 3 * t..3 * t + 3;
                e.pos.extend_from_slice(&p.pos[i.clone()]); e.nrm.extend_from_slice(&p.nrm[i.clone()]); e.uv.extend_from_slice(&p.uv[i.clone()]); e.col.extend_from_slice(&p.col[i.clone()]);
                if !p.rank.is_empty() { e.rank.extend_from_slice(&p.rank[i]); }
            }
            if !r.pos.is_empty() { road.push(r); }
            if !s.pos.is_empty() { sec.push(s); }
        }
    }
    let ntri: usize = main.iter().map(|p| p.pos.len() / 3).sum();
    let mut objects: Vec<Placed> = Vec::new();
    let mut kept_nodes: Vec<i64> = Vec::new();
    let mut sprites = Vec::new();
    let mut sprite_sets: Vec<i32> = Vec::new();
    let mut nmesh = 0;
    let mut pstats = String::new();
    if with_objects {
        let t1 = std::time::Instant::now();
        let place = racer_glue::placement::view_placement(&data_root.join("tracks"), dir)?;
        pstats = format!("{} (placed in {:.1} s)", place.stats, t1.elapsed().as_secs_f32());
        let mut cache: HashMap<String, Option<Rc<Vec<Part>>>> = HashMap::new();
        let skip_idx: Option<(usize, usize)> = std::env::var("RV_SKIP_IDX").ok().and_then(|v| { let (a, b) = v.split_once('-')?; Some((a.parse().ok()?, b.parse().ok()?)) });
        for (oi, (name, m)) in place.objects.iter().enumerate() {
            if skip_idx.map_or(false, |(a, b)| oi >= a && oi < b) { continue; }
            if let Ok(v) = std::env::var("RV_SKIP_OBJ") { if v.split(',').any(|p| !p.is_empty() && name.starts_with(p)) { continue; } }
            let parts = cache.entry(name.clone()).or_insert_with(|| {
                let ob = folder.file(&format!("{name}.3do")).or_else(|| racer_glue::objects::OBJ_ALIAS.iter().find(|(a, _)| a == name).and_then(|(_, m)| folder.file(&format!("{m}.3do"))))?;
                let po = place.lap.get(name).map_or_else(ParseOpts::default, |&(lappos, laplen)| ParseOpts { lappos, laplen, ..Default::default() });
                let p = parse_3do_bytes(&ob, Path::new(name), &po).ok()?;
                let parts = extract(&p.mesh, &Opts { track: true, livery: name.clone(), ..Default::default() });
                (!parts.is_empty()).then(|| Rc::new(parts))
            });
            let Some(parts) = parts.clone() else { continue };
            if std::env::var_os("RV_LIST_OBJ").is_some() { eprintln!("obj {name} at {:.0} {:.0} {:.0} up {:.3} row0 {:.3} {:.3} {:.3} row2 {:.3} {:.3} {:.3}", m[0][3], m[1][3], m[2][3], m[1][1], m[0][0], m[0][1], m[0][2], m[2][0], m[2][1], m[2][2]); }
            objects.push(Placed { name: name.clone(), parts, m: *m, set: -1 });
            kept_nodes.push(place.nodes[oi]);
        }
        nmesh = cache.values().filter(|v| v.is_some()).count();
        sprites = place.sprites;
        if let Some(l) = lap.as_mut().filter(|l| l.table_len().0 > 0) {
            let sv = racer_data::trackobjs::segment_visibility(&b, false);
            let mut all: Vec<f64> = sv.segs.iter().copied().filter(|v| v.is_finite()).collect();
            all.sort_by(|a, b| a.total_cmp(b));
            let mut nroad = 0usize;
            let mut own = |node: i64, x: f32, z: f32, name: &str| -> i32 {
                let Some(v) = sv.vis.get(&node) else { return -1 };
                let segs: Vec<f64> = v.iter().enumerate().filter(|(k, on)| **on && sv.segs[*k].is_finite()).map(|(k, _)| sv.segs[k]).collect();
                match l.roadside_at(&segs, &all, x as f64, -(z as f64)) {
                    Some(s) => {
                        nroad += 1;
                        if std::env::var_os("RV_ROADSIDE_LOG").is_some() { eprintln!("racer_view: R-22 {name} at ({x:.0}, {z:.0}) owned by {:?} also drawn from s {s:.0}", segs.iter().map(|v| v.round()).collect::<Vec<_>>()); }
                        l.add_roadside_set(segs, s)
                    }
                    None => l.add_set(segs),
                }
            };
            sprite_sets = sprites.iter().map(|s| own(s.node, s.pos[0], s.pos[2], &s.tex)).collect();
            for (o, node) in objects.iter_mut().zip(kept_nodes.iter()) { o.set = own(*node, o.m[0][3], o.m[2][3], &o.name); }
            eprintln!("racer_view: R-22: {nroad} objects and sprites beside a stretch their owning segments miss are also drawn from it");
            if crate::bake::track_key(dir) == "nurburgring" && std::env::var("RV_VEIL_SEG").map_or(true, |v| v != "0") {
                l.set_all_segs(sv.segs.clone());
                let mut nveil = 0;
                for (o, node) in objects.iter_mut().zip(kept_nodes.iter()) {
                    let n = o.name.to_lowercase();
                    let veil = (n.starts_with("half") && n.len() == 6) || ["adena-r2", "bergw-r1", "breid-ra", "wehr-r1b", "bkbill"].contains(&n.as_str());
                    let Some(v) = sv.vis.get(node).filter(|_| veil) else { continue };
                    let lead = match n.as_str() { "adena-r2" | "breid-ra" => 150.0, "bkbill" => 400.0, _ => 0.0 };
                    let mut all: Vec<(f64, bool)> = sv.segs.iter().cloned().zip(v.iter().cloned()).filter(|(s, _)| s.is_finite()).collect();
                    all.sort_by(|a, b| a.0.total_cmp(&b.0));
                    let seen = l.veil_window(&all.iter().map(|x| x.1).collect::<Vec<_>>(), lead, 200.0);
                    let owning: Vec<f64> = all.iter().filter(|x| x.1).map(|x| x.0).collect();
                    o.set = l.add_veil_set(owning, seen); nveil += 1;
                }
                eprintln!("racer_view: {nveil} veils are drawn only from the segments that list them");
            }
            eprintln!("racer_view: lap window ownership: {} of {} objects, {} of {} sprites carry owning segments ({} distinct sets)", objects.iter().filter(|o| o.set <= -2).count(), objects.len(), sprite_sets.iter().filter(|&&k| k <= -2).count(), sprites.len(), l.sets.len());
        }
    }
    if nsec > 0 && !objects.is_empty() && !sec.is_empty() && std::env::var("RV_SEC_GHOST").map_or(true, |v| v != "0") {
        let (nplace, nface) = drop_section_ghosts(&mut sec, &mesh, &secsrc, &b, &objects, dir);
        eprintln!("racer_view: R-32: {nplace} placements the objects draw were also drawn displaced as landmass sections: {nface} section faces dropped");
    }
    if !sec.is_empty() && std::env::var("RV_SEC_FLOOR").map_or(true, |v| v != "0") {
        let mut ground: Vec<Part> = road.clone();
        for o in &objects {
            let m = o.mat4();
            for p in o.parts.iter() { ground.push(Part { tex: p.tex.clone(), pos: p.pos.iter().map(|v| m.transform_point3(bevy::math::Vec3::from(*v)).to_array()).collect(), ..Default::default() }); }
        }
        let n = crate::holefill::sec_floors_up(&mut sec, &ground, &road, crate::trackmat::sec_cull_sign());
        eprintln!("racer_view: R-11: {n} flat landmass faces over open ground turned to face up");
    }
    let stats = format!("track {dir}: main mesh {} triangles in {} parts; {} placed objects ({} distinct meshes), {} sprites; parsed in {:.1} s{}{}",
        ntri, main.len(), objects.len(), nmesh, sprites.len(), t0.elapsed().as_secs_f32(), if pstats.is_empty() { "" } else { "; " }, pstats);
    if sprite_sets.len() != sprites.len() { sprite_sets = vec![-1; sprites.len()]; }
    Ok(TrackScene { folder, main, road, sec, objects, sprites, stats, lap, sprite_sets, bandtag })
}

fn sec_key(t: &[[f32; 3]]) -> [i64; 4] {
    let c = |j: usize| ((t[0][j] + t[1][j] + t[2][j]) / 3.0 * 64.0).round_ties_even() as i64;
    let (a, b) = ([t[1][0] - t[0][0], t[1][1] - t[0][1], t[1][2] - t[0][2]], [t[2][0] - t[0][0], t[2][1] - t[0][1], t[2][2] - t[0][2]]);
    let n = [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]];
    [c(0), c(1), c(2), ((n[0] * n[0] + n[1] * n[1] + n[2] * n[2]).sqrt() * 0.5 * 1e5).round_ties_even() as i64]
}

pub const GHOST_SLACK: f32 = 1.0;

pub fn copies_apart(t: &[f64; 7], om: &bevy::math::Mat4, pts: &[[f32; 3]]) -> f32 {
    let pm = racer_glue::scenery::placement_matrix(t);
    let s2 = { let s = if t[6] <= 0.0 { 1.0 } else { t[6] }; s * s };
    pts.iter().map(|q| {
        let w = [q[0] as f64 - pm[0][3], q[1] as f64 - pm[1][3], q[2] as f64 - pm[2][3]];
        let l: [f64; 3] = std::array::from_fn(|j| (pm[0][j] * w[0] + pm[1][j] * w[1] + pm[2][j] * w[2]) / s2);
        om.transform_point3(bevy::math::Vec3::new(l[0] as f32, l[2] as f32, -l[1] as f32)).distance(bevy::math::Vec3::new(q[0], q[2], -q[1]))
    }).fold(0.0, f32::max)
}

pub fn is_section_ghost(apart: f32, section_faces: usize, object_faces: usize) -> bool { apart > GHOST_SLACK && object_faces >= section_faces }

fn drop_section_ghosts(sec: &mut Vec<Part>, mesh: &racer_data::parse3do::Mesh3do, secsrc: &[u32], tdo: &[u8], objects: &[Placed], dir: &str) -> (usize, usize) {
    let Ok(pls) = racer_data::trackobjs::classic_placements(tdo) else { return (0, 0) };
    let nsec = secsrc.len();
    if mesh.tris.len() < nsec { return (0, 0); }
    let k0 = mesh.tris.len() - nsec;
    let mut by_name: HashMap<&str, Vec<(bevy::math::Mat4, f32, f32, usize)>> = HashMap::new();
    for o in objects { by_name.entry(o.name.as_str()).or_default().push((o.mat4(), o.m[0][3], -o.m[2][3], o.parts.iter().map(|p| p.pos.len() / 3).sum())); }
    let mut reach: HashMap<u32, (f32, usize, usize)> = HashMap::new();
    for (i, &pi) in secsrc.iter().enumerate() {
        let Some((nm, t)) = pls.get(pi as usize) else { continue };
        let low = nm.to_lowercase();
        let Some(boxes) = by_name.get(low.as_str()) else { continue };
        let Some(&(om, _, _, nobj)) = boxes.iter().find(|b| (b.1 as f64 - t[0]).abs() < 0.5 && (b.2 as f64 - t[1]).abs() < 0.5) else { continue };
        let e = reach.entry(pi).or_insert((0.0, 0, nobj));
        e.1 += 1;
        e.0 = e.0.max(copies_apart(t, &om, &mesh.tris[k0 + i].p));
    }
    let ghost = |pi: u32| reach.get(&pi).is_some_and(|e| is_section_ghost(e.0, e.1, e.2));
    let bad: Vec<usize> = (0..nsec).filter(|&i| ghost(secsrc[i])).collect();
    if bad.is_empty() { return (0, 0); }
    if std::env::var_os("RV_SEC_GHOST_LOG").is_some() {
        let mut names: Vec<String> = reach.iter().filter(|e| is_section_ghost(e.1 .0, e.1 .1, e.1 .2)).map(|(pi, e)| { let (nm, t) = &pls[*pi as usize]; format!("{} at ({:.0}, {:.0}) pitch {:.4} roll {:.4}: {:.1} m apart; {} section faces, {} object faces", nm.to_lowercase(), t[0], t[1], t[4], t[5], e.0, e.1, e.2) }).collect();
        names.sort();
        for n in names { eprintln!("racer_view: R-32 ghost {n}"); }
    }
    let sm = racer_data::parse3do::Mesh3do { tris: bad.iter().map(|&i| mesh.tris[k0 + i].clone()).collect(), textures: mesh.textures.clone(), groups: vec![0; bad.len()] };
    let keys: std::collections::HashSet<(String, [i64; 4])> = extract(&sm, &Opts { track: true, livery: dir.to_string(), ..Default::default() }).iter()
        .flat_map(|p| p.pos.chunks_exact(3).map(|t| (p.tex.clone(), sec_key(t))).collect::<Vec<_>>()).collect();
    let mut nface = 0usize;
    for p in sec.iter_mut() {
        let keep: Vec<bool> = (0..p.pos.len() / 3).map(|t| !keys.contains(&(p.tex.clone(), sec_key(&p.pos[3 * t..3 * t + 3])))).collect();
        if keep.iter().all(|&k| k) { continue; }
        let pick = |v: &Vec<[f32; 3]>| -> Vec<[f32; 3]> { v.chunks_exact(3).zip(keep.iter()).filter(|(_, k)| **k).flat_map(|(c, _)| c.to_vec()).collect() };
        nface += keep.iter().filter(|&&k| !k).count();
        let has_rank = p.rank.len() == p.pos.len();
        p.pos = pick(&p.pos); p.nrm = pick(&p.nrm);
        p.uv = p.uv.chunks_exact(3).zip(keep.iter()).filter(|(_, k)| **k).flat_map(|(c, _)| c.to_vec()).collect();
        p.col = p.col.chunks_exact(3).zip(keep.iter()).filter(|(_, k)| **k).flat_map(|(c, _)| c.to_vec()).collect();
        if has_rank { p.rank = p.rank.chunks_exact(3).zip(keep.iter()).filter(|(_, k)| **k).flat_map(|(c, _)| c.to_vec()).collect(); }
    }
    sec.retain(|p| !p.pos.is_empty());
    (reach.values().filter(|e| is_section_ghost(e.0, e.1, e.2)).count(), nface)
}

#[cfg(test)]
mod tests {
    use super::*;
    use bevy::math::{Mat4, Quat, Vec3};

    fn object_matrix(t: &[f64; 7]) -> Mat4 {
        Mat4::from_translation(Vec3::new(t[0] as f32, t[2] as f32, -t[1] as f32)) * Mat4::from_quat(Quat::from_rotation_y(t[3] as f32))
    }
    fn place(t: &[f64; 7], p: [f64; 3]) -> [f32; 3] {
        let m = racer_glue::scenery::placement_matrix(t);
        std::array::from_fn(|r| (m[r][0] * p[0] + m[r][1] * p[1] + m[r][2] * p[2] + m[r][3]) as f32)
    }

    #[test]
    fn the_two_copies_of_a_turned_placement_coincide_and_a_pitched_wall_does_not() {
        let wall = [[0.0, 0.0, 0.0], [320.0, 0.0, 0.0], [320.0, 0.0, 3.0], [0.0, 0.0, 3.0]];
        let flat = [-893.1, -2237.3, 620.2, -3.1417, 0.0, 0.0, 1.0];
        let pts: Vec<[f32; 3]> = wall.iter().map(|p| place(&flat, *p)).collect();
        assert!(copies_apart(&flat, &object_matrix(&flat), &pts) < 0.01, "a yaw-only placement: both pipelines put it in one place");
        let pitched = [-893.1, -2237.3, 620.2, -3.1417, 0.0265, 0.0, 1.0];
        let pts: Vec<[f32; 3]> = wall.iter().map(|p| place(&pitched, *p)).collect();
        let d = copies_apart(&pitched, &object_matrix(&pitched), &pts);
        assert!((d - 8.5).abs() < 0.3, "the far end 320 m x sin(0.0265) apart: {d}");
        assert!(is_section_ghost(d, 2, 2));
        let big = [10.0, 20.0, 5.0, 0.7, 0.0, 0.0, 2.0];
        let pts: Vec<[f32; 3]> = wall.iter().map(|p| place(&big, *p)).collect();
        let om = object_matrix(&big) * Mat4::from_scale(Vec3::splat(2.0));
        assert!(copies_apart(&big, &om, &pts) < 0.01);
    }

    #[test]
    fn a_section_copy_stays_where_the_copies_agree_or_the_object_draws_less() {
        assert!(!is_section_ghost(GHOST_SLACK * 0.9, 2, 2), "within the slack: the copies coincide");
        assert!(is_section_ghost(GHOST_SLACK + 0.5, 2, 2));
        assert!(!is_section_ghost(9.9, 12, 2), "the object draws 2 of the 12 faces: the section copy is all there is of the rest");
    }
}
