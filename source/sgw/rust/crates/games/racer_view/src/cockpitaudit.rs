// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
#![cfg(test)]
use crate::camera::Viewpoint;
use crate::meshbuild::{extract, Opts, Part};
use bevy::math::{Quat, Vec3};

pub struct Pit {
    pub label: String, pub interior: crate::interior::Interior, pub team: bool, pub view: Viewpoint,
    pub body: Vec<Part>,
    pub set55: Option<(Vec<Part>, (f32, f32))>,
}

pub fn data_root() -> Option<std::path::PathBuf> {
    let root = std::path::PathBuf::from(std::env::var("HOME").unwrap_or_default()).join("sgw/SAT/jrpkg/data/gamedata");
    (root.join("cars/1967-X/c26").exists() && root.join("Mods/GEM+/classic55.cst").exists()).then_some(root)
}

fn model55(view: &std::path::Path) -> std::path::PathBuf {
    let mut fs: Vec<std::path::PathBuf> = std::fs::read_dir(view).unwrap().flatten().map(|e| e.path()).filter(|p| { let l = p.file_name().unwrap().to_string_lossy().to_lowercase(); l.len() > 5 && l.ends_with("d.3do") && l[..l.len() - 5].chars().all(|c| c.is_ascii_alphanumeric()) }).collect();
    fs.sort();
    fs[0].clone()
}

pub fn all_pits() -> Option<Vec<Pit>> {
    let root = data_root()?;
    let cache = std::env::temp_dir().join(format!("racer_view_audit_{}_{:?}", std::process::id(), std::thread::current().id()));
    std::fs::create_dir_all(&cache).unwrap();
    let lotus = crate::cars::load_car(&root, &cache, &crate::cars::YOU).unwrap();
    let lint = lotus.interior.as_ref().unwrap();
    let lv = racer_data::carset::folder_view(&root.join("cars/cars67/lotus"), &cache).unwrap();
    let body: Vec<Part> = lotus.body.iter().filter(|p| !crate::cars::is_driver_part(&p.tex) && !crate::cars::is_own_steering_wheel(&p.tex) && !matches!(p.tex.as_str(), "axlelot" | "pipe3"))
        .map(|p| { let mut q = Part { tex: p.tex.clone(), ..Default::default() }; for tr in p.pos.chunks_exact(3) { if tr.iter().all(|v| v[2].abs() <= 0.30) { q.pos.extend_from_slice(tr); } } q }).collect();
    let mut out = vec![Pit { label: "Lotus".into(), interior: lint.clone(), team: false, view: crate::teamcockpit::viewpoint("Lotus"), set55: None, body }];
    for (spec, _) in crate::cars::ALL.iter().filter(|a| !a.0.lotus) {
        let tail = spec.folder.strip_prefix("1967-X/").unwrap();
        let tv = racer_data::carset::folder_view(&root.join("cars").join(spec.folder), &cache).unwrap();
        let t = crate::teamcockpit::load(&tv, &format!("{tail}d.3do"), spec.name, lint, &lv, spec.name, None).unwrap();
        out.push(Pit { label: spec.name.to_string(), interior: t.interior, team: true, view: t.view, set55: None, body: vec![] });
    }
    for k in 0..9 {
        let key = format!("55s{k}");
        let e = crate::cars::entrants_in(&root, &cache, &key, 0).unwrap();
        let m = crate::cars::load_car(&root, &cache, &e.you).unwrap();
        let view = std::path::Path::new(e.you.view.unwrap());
        let t = crate::teamcockpit::load55(view, e.you.name, lint, &lv, [m.body_off[0], m.body_off[1]]).unwrap();
        out.push(Pit { label: format!("{key} {}", e.you.name), interior: t.interior, team: true, view: t.view, set55: Some((classic_ref(&model55(view)), t.shift)), body: vec![] });
    }
    let _ = std::fs::remove_dir_all(cache);
    Some(out)
}

pub fn project(v: &Viewpoint, p: Vec3) -> Option<(f32, f32)> {
    let q = Quat::from_rotation_z(-v.pitch.to_radians());
    let (f, up) = (q * Vec3::X, q * Vec3::Y);
    let right = f.cross(up);
    let d = p - v.eye;
    let z = d.dot(f);
    if z <= 1e-4 { return None; }
    let fpx = 406.0 / (v.fov_y.to_radians() / 2.0).tan();
    Some((640.0 + fpx * d.dot(right) / z, 406.0 - fpx * d.dot(up) / z))
}

pub fn drawn_glass(p: &Pit) -> Vec<crate::interior::Glass> {
    (if p.team { crate::interior::glass_quads } else { crate::interior::glass })(&p.interior.mirrors, p.view.eye, p.interior.glass_tex)
}

fn bbox(vs: impl Iterator<Item = Vec3>) -> (Vec3, Vec3) { vs.fold((Vec3::splat(f32::INFINITY), Vec3::splat(f32::NEG_INFINITY)), |(a, b), v| (a.min(v), b.max(v))) }

pub fn holder(p: &Pit, side: f32, at: Vec3) -> Option<(Vec3, Vec3)> {
    let mut best: Option<(f32, (Vec3, Vec3))> = None;
    for m in p.interior.mirrors.iter().filter(|m| !m.tex.eq_ignore_ascii_case(p.interior.glass_tex)) {
        let vs: Vec<Vec3> = m.pos.iter().map(|v| Vec3::from(*v)).filter(|v| v.z.signum() == side).collect();
        if vs.is_empty() { continue; }
        let (mn, mx) = bbox(vs.into_iter());
        if !(mn.y <= at.y && at.y <= mx.y && mn.z <= at.z && at.z <= mx.z) { continue; }
        let area = (mx.y - mn.y) * (mx.z - mn.z);
        if best.is_none_or(|b| area < b.0) { best = Some((area, (mn, mx))); }
    }
    best.map(|b| b.1)
}

pub struct MirrorFit { pub side: f32, pub r: f32, pub off_disc: f32, pub off_holder: Option<f32>, pub plain_rim: bool }

pub fn mirror_fits(p: &Pit) -> Vec<MirrorFit> {
    let d2 = |a: (f32, f32), b: (f32, f32)| ((a.0 - b.0).powi(2) + (a.1 - b.1).powi(2)).sqrt();
    let mut out = vec![];
    for g in drawn_glass(p) {
        let (mn, mx) = bbox(p.interior.mirrors.iter().filter(|m| m.tex.eq_ignore_ascii_case(p.interior.glass_tex)).flat_map(|m| m.pos.iter().map(|v| Vec3::from(*v))).filter(|v| v.z.signum() == g.side));
        let dc = (mn + mx) / 2.0;
        let (gn, gx) = bbox(g.part.pos.iter().map(|v| Vec3::from(*v)));
        let gc = project(&p.view, (gn + gx) / 2.0).unwrap();
        let a = project(&p.view, dc).unwrap();
        let r = (project(&p.view, Vec3::new(dc.x, mx.y, dc.z)).unwrap().1 - a.1).abs();
        let h = holder(p, g.side, dc);
        let plain_rim = h.is_some_and(|(hn, hx)| (hx.y - hn.y) * (hx.z - hn.z) <= 1.5 * (mx.y - mn.y) * (mx.z - mn.z));
        out.push(MirrorFit { side: g.side, r, off_disc: d2(a, gc), off_holder: h.and_then(|(hn, hx)| project(&p.view, (hn + hx) / 2.0)).map(|h| d2(h, gc)), plain_rim });
    }
    out
}

#[test]
fn every_mirror_glass_sits_in_its_holder() {
    let Some(pits) = all_pits() else { return };
    let mut n = 0;
    for p in &pits {
        let fits = mirror_fits(p);
        assert_eq!(fits.len(), 2, "{}: two mirrors", p.label);
        for f in fits {
            eprintln!("mirror {:28} side {:+}: r {:5.1} px, off the disc {:4.1} px ({:.3} r), off the holder {} {}", p.label, f.side, f.r, f.off_disc, f.off_disc / f.r,
                f.off_holder.map_or("-".into(), |h| format!("{h:4.1} px ({:.3} r)", h / f.r)), if f.plain_rim { "" } else { "(rim art with its mount: not compared)" });
            assert!(f.off_disc <= 0.10 * f.r, "{} side {}: the glass {:.1} px off its disc (r {:.1})", p.label, f.side, f.off_disc, f.r);
            if f.plain_rim { assert!(f.off_holder.is_some_and(|h| h <= 0.12 * f.r), "{} side {}: the glass off its holder {:?} px (r {:.1})", p.label, f.side, f.off_holder, f.r); }
            n += 1;
        }
    }
    assert_eq!(n, 32);
}

fn first_hit<'a>(parts: impl Iterator<Item = &'a Part>, o: Vec3, d: Vec3, keep: Option<&dyn Fn(&[[f32; 3]]) -> bool>) -> Option<(f32, String)> {
    let mut best: Option<(f32, String)> = None;
    for p in parts {
        for tr in p.pos.chunks_exact(3) {
            let (a, b, c) = (Vec3::from(tr[0]), Vec3::from(tr[1]), Vec3::from(tr[2]));
            let (e1, e2) = (b - a, c - a);
            let h = d.cross(e2);
            let det = e1.dot(h);
            if det.abs() < 1e-10 { continue; }
            let s = o - a;
            let u = s.dot(h) / det;
            if !(0.0..=1.0).contains(&u) { continue; }
            let q = s.cross(e1);
            let v = d.dot(q) / det;
            if v < 0.0 || u + v > 1.0 { continue; }
            let t = e2.dot(q) / det;
            if t <= 1e-4 || best.as_ref().is_some_and(|bb| t >= bb.0) { continue; }
            if keep.is_some_and(|f| !f(tr)) { continue; }
            best = Some((t, p.tex.clone()));
        }
    }
    best
}

fn lower_rays(v: &Viewpoint, aspect: f32) -> Vec<(Vec3, f32)> {
    let q = Quat::from_rotation_z(-v.pitch.to_radians());
    let (f, up) = (q * Vec3::X, q * Vec3::Y);
    let right = f.cross(up);
    let ty = (v.fov_y.to_radians() / 2.0).tan();
    let mut out = vec![];
    for i in 0..=40 { for j in 1..=12 {
        let (sx, sy) = (-1.0 + 2.0 * i as f32 / 40.0, j as f32 / 12.0);
        let d = (f + right * (sx * ty * aspect) - up * (sy * ty)).normalize();
        out.push((d, d.dot(f)));
    } }
    out
}

fn drawn_opaque(p: &Pit) -> Vec<Part> {
    let i = &p.interior;
    let mut v: Vec<Part> = i.dash.iter().chain(i.mirrors.iter().filter(|m| !(p.team && m.tex.eq_ignore_ascii_case(i.glass_tex)))).chain(&i.steer).chain(&i.hands).cloned().collect();
    v.extend(drawn_glass(p).into_iter().map(|g| g.part));
    v.extend(p.body.iter().cloned());
    v
}

fn classic_ref(file: &std::path::Path) -> Vec<Part> {
    use racer_data::parse3do::{parse_3do, EnvOpts, ParseOpts};
    let mx = parse_3do(file, &ParseOpts { env: EnvOpts { lod_pick_max: true, ..EnvOpts::default() }, ..ParseOpts::default() }).unwrap();
    let mut ps = extract(&mx.mesh, &Opts { track: false, maxlat: 9.0, exclude: vec!["ltraymap".into(), "lshad".into()], ..Default::default() });
    use crate::teamcockpit as tc;
    ps.retain(|p| { let l = p.tex.to_lowercase(); !(tc::is_skip(&l) || tc::is_hand(&l) || tc::is_wheel(&l) || tc::is_win(&l) || tc::is_running_gear(&l) || tc::is_static_mirror(&l) || tc::is_wheel55_lo(&l)
        || l == "mirror" || l.ends_with("rim") || l.ends_with("face") || l.ends_with("suit") || l.ends_with("shift") || l.ends_with("scrn") || l == "tempfade") });
    ps
}

fn view_audit(p: &Pit, aspect: f32, near: f32, refp: Option<&[Part]>) -> (usize, usize, usize) {
    let drawn = drawn_opaque(p);
    let rays = lower_rays(&p.view, aspect);
    let (mut clipped, mut through) = (0, 0);
    let (sx, sy) = p.set55.as_ref().map_or((0.0, 0.0), |s| s.1);
    let eye_ref = Vec3::new(p.view.eye.x - sx, p.view.eye.y - sy, 0.0);
    let front = |tr: &[[f32; 3]]| { let (a, b, c) = (Vec3::from(tr[0]), Vec3::from(tr[1]), Vec3::from(tr[2])); (b - a).cross(c - a).dot((a + b + c) / 3.0 - eye_ref) > 0.0 };
    for (d, depth) in &rays {
        let h = first_hit(drawn.iter(), p.view.eye, *d, None);
        if h.as_ref().is_some_and(|h| h.0 * depth < near) { clipped += 1; }
        if let (Some(h), true) = (h.as_ref(), std::env::var_os("AUDIT_LOWNEAR").is_some()) { if h.0 * depth < 0.20 { eprintln!("   lownear {} aspect {aspect}: '{}' at {:?}", p.label, h.1, p.view.eye + *d * h.0); } }
        if let Some(r) = refp {
            if let Some(rh) = first_hit(r.iter(), eye_ref, *d, Some(&front)).filter(|rh| rh.0 < 1.2) {
                if h.as_ref().is_none_or(|h| h.0 > rh.0 + 0.05) {
                    through += 1;
                    if std::env::var_os("AUDIT_RAYS").is_some() { eprintln!("   through {}: ray {d:?} classic '{}' at {:.2} m, drawn {:?}", p.label, rh.1, rh.0, h); }
                }
            }
        }
    }
    (clipped, through, rays.len())
}

fn upper_reveals(p: &Pit, aspect: f32) -> usize {
    let drawn = drawn_opaque(p);
    let q = Quat::from_rotation_z(-p.view.pitch.to_radians());
    let (f, up) = (q * Vec3::X, q * Vec3::Y);
    let ty = (p.view.fov_y.to_radians() / 2.0).tan();
    let mut n = 0;
    for i in 0..=40 { for j in 0..=12 {
        let d = (f + f.cross(up) * (i as f32 / 20.0 - 1.0) * ty * aspect + up * (j as f32 / 12.0) * ty).normalize();
        if let Some(h) = first_hit(drawn.iter(), p.view.eye, d, None).filter(|h| h.0 * d.dot(f) < 0.20) {
            n += 1;
            if std::env::var_os("AUDIT_RAYS").is_some() { let at = p.view.eye + d * h.0; eprintln!("   above {}: '{}' at {at:?}", p.label, h.1); }
        }
    } }
    n
}

#[test]
fn no_cockpit_is_cut_by_the_near_plane_or_see_through() {
    let Some(pits) = all_pits() else { return };
    let near = crate::camera::cockpit_near();
    let mut bad = vec![];
    for p in &pits {
        let refp = p.set55.as_ref().map(|s| s.0.clone());
        for aspect in [2.43f32, 3.3] {
            let (c, t, n) = view_audit(p, aspect, near, refp.as_deref());
            let (c20, _, _) = view_audit(p, aspect, 0.20, None);
            let u = upper_reveals(p, aspect);
            eprintln!("view {:28} aspect {aspect:.2}: near-clipped {c:3} of {n} (at the old 0.20 m: {c20:3}), see-through {t:3} ({:.1} %), above the eye nearer than 0.20 m {u}", p.label, 100.0 * t as f32 / n as f32);
            if c > 0 || t as f32 > 0.02 * n as f32 || u > 0 { bad.push(format!("{} at {aspect}: near-clipped {c}, see-through {t} of {n}, near above the eye {u}", p.label)); }
        }
    }
    assert!(bad.is_empty(), "{bad:#?}");
}

#[test]
fn view_audit_probe() {
    let Ok(car) = std::env::var("RAY_CAR") else { return };
    let Some(pits) = all_pits() else { return };
    for p in pits.iter().filter(|p| p.label.starts_with(&car)) {
        let refp = p.set55.as_ref().map(|s| s.0.clone());
        eprintln!("{:?}", view_audit(p, 2.43, crate::camera::cockpit_near(), refp.as_deref()));
    }
}
