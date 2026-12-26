// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use crate::meshbuild::{extract, Opts, Part};
use racer_data::parse3do::{parse_3do, ParseOpts};
use std::path::{Path, PathBuf};

pub const WHEELS: [(f32, f32, bool, f32, f32); 4] = [(1.05, -0.62, true, 0.31, 0.17), (1.05, 0.62, true, 0.31, 0.17), (-1.15, -0.66, false, 0.34, 0.22), (-1.15, 0.66, false, 0.34, 0.22)];
pub const BODY_FLOOR: f32 = 0.09;
pub const SLEEVE_TEX: &[&str] = &["arml", "armr", "arms", "ferarms", "fersho", "fehand", "braarms", "brasho", "brhand", "frarm", "frarm2", "frarm3", "drvarms", "bmhand", "sho128",
    "eagarm", "eagarms", "eahand", "coparms", "copsho", "cohand", "lotarms", "lotsho", "lohand", "honarms", "honsho", "handho", "300arms", "300sho", "300hnd", "115arms", "115sho", "115hnd",
    "312arms", "312sho", "312hnd", "b24arms", "b24sho", "b24hnd", "t1garm2", "t1ghn3", "t81arms", "t81sho", "t81hn3"];

#[derive(Clone, Copy, Debug)]
pub struct CarSpec {
    pub name: &'static str,
    pub folder: &'static str,
    pub wrapper: &'static str,
    pub lotus: bool,
    pub view: Option<&'static str>,
}

pub const ALL: [(CarSpec, &str); 7] = [
    (CarSpec { name: "Lotus", folder: "cars67/lotus", wrapper: "lotd", lotus: true, view: None }, "J Clarkin"),
    (CarSpec { name: "Eagle", folder: "1967-X/c06", wrapper: "gur9a", lotus: false, view: None }, "D Gurnley"),
    (CarSpec { name: "Ferrari", folder: "1967-X/c26", wrapper: "amo3a", lotus: false, view: None }, "C Amond"),
    (CarSpec { name: "Brabham", folder: "1967-X/c09", wrapper: "bra1a", lotus: false, view: None }, "J Brabbin"),
    (CarSpec { name: "Cooper", folder: "1967-X/c20", wrapper: "bon11a", lotus: false, view: None }, "J Bonnevik"),
    (CarSpec { name: "Honda", folder: "1967-X/c28", wrapper: "sur7a", lotus: false, view: None }, "J Surtell"),
    (CarSpec { name: "BRM", folder: "1967-X/c17", wrapper: "ste8a", lotus: false, view: None }, "J Stewell"),
];

pub const YOU: CarSpec = ALL[0].0;
pub const FIELD: [CarSpec; 6] = [ALL[1].0, ALL[2].0, ALL[3].0, ALL[4].0, ALL[5].0, ALL[6].0];

#[derive(Clone, Debug)]
pub struct Entrants { pub you: CarSpec, pub field: Vec<CarSpec>, pub drivers: Vec<String> }

pub fn entrants(player: &str, nai: usize) -> Entrants {
    let l = player.trim().to_lowercase();
    let you = ALL.iter().find(|(c, _)| c.name.to_lowercase() == l).map(|(c, _)| c.clone()).unwrap_or(YOU);
    let others: Vec<&(CarSpec, &str)> = ALL.iter().filter(|(c, _)| c.name != you.name).collect();
    let pick: Vec<&&(CarSpec, &str)> = (0..nai).map(|i| &others[i % others.len()]).collect();
    Entrants { you, field: pick.iter().map(|e| e.0.clone()).collect(), drivers: pick.iter().enumerate().map(|(i, e)| racer_data::names::standings_label(i + 1, e.1, e.0.name)).collect() }
}

pub fn is_key55(car: &str) -> bool { let l = car.trim().to_ascii_lowercase(); l.len() == 4 && l.starts_with("55s") && l.as_bytes()[3].is_ascii_digit() }

fn leak(s: &str) -> &'static str { Box::leak(s.to_string().into_boxed_str()) }

pub fn entrants_in(data_root: &Path, cache: &Path, player: &str, nai: usize) -> Result<Entrants, String> {
    if !is_key55(player) { return Ok(entrants(player, nai)); }
    let ms = racer_data::carset::modset_specs(data_root, "55", "classic55", cache, true)?;
    let spec = |r: &racer_data::carset::Row| CarSpec { name: leak(ms.display.get(&r.key).map(|s| s.as_str()).unwrap_or(&r.key)), folder: leak(r.body.rsplit_once('.').map_or(&r.body, |x| x.0)), wrapper: leak(&r.wrap), lotus: false, view: Some(leak(&r.view)) };
    let key = player.trim().to_ascii_lowercase();
    let me = ms.rows.iter().find(|r| r.key == key).ok_or_else(|| format!("{player}: not a car of the 1955 set"))?;
    let others: Vec<&racer_data::carset::Row> = ms.rows.iter().filter(|r| r.key != me.key).take(nai.min(8)).collect();
    Ok(Entrants { you: spec(me), field: others.iter().map(|r| spec(r)).collect(), drivers: others.iter().enumerate().map(|(i, r)| racer_data::names::standings_label(i + 1, &r.driver, ms.display.get(&r.key).map(|s| s.as_str()).unwrap_or(&r.key))).collect() })
}

pub const LOTUS_EXCLUDE: [&str; 30] = ["ltraymap", "lshad", "lohand", "lotarms", "dash7a", "windlot", "lotblack", "driver5", "lotbody", "lotsho", "knees", "neck", "lid", "arms",
    "mirror", "lotmirt", "lrm", "lrimext", "lotubase", "lotubas2", "sterlot", "lotster", "lsterlog", "pipe3", "plaface", "plahelm", "dash7", "ldashr", "front1", "front3"];
pub const DRIVER_TEX: [&str; 7] = ["driver5", "lotbody", "lotsho", "knees", "neck", "lid", "arms"];
pub const LOTUS_EXCLUDE_GROUPS: [i64; 4] = [6600, 3560, 27288, 39792];

pub struct CarModel {
    pub name: String,
    pub body: Vec<Part>,
    pub driver: Vec<Part>,
    pub wheels: Vec<Vec<Part>>,
    pub body_off: [f32; 3],
    pub interior: Option<crate::interior::Interior>,
    pub wheelspec: [(f32, f32, bool, f32, f32); 4],
    pub textures: crate::folder::Folder,
    pub suit_arms: Option<std::rc::Rc<crate::mip::Rgba>>,
}

fn is_skin_name(l: &str, suffix: &str) -> bool {
    let Some(stem) = l.strip_suffix(suffix) else { return false };
    let stem = stem.trim_end_matches(|c: char| c.is_ascii_digit());
    !stem.is_empty() && stem.chars().all(|c| c.is_ascii_lowercase())
}

pub fn is_helmet_part(tex: &str) -> bool { is_skin_name(&tex.to_lowercase(), "helm") }

pub fn is_driver_part(tex: &str) -> bool {
    let t = tex.to_lowercase();
    SLEEVE_TEX.contains(&t.as_str())
        || ["helm", "face", "knee", "neck", "visor", "hnd", "sho", "arms", "mirror", "mirt", "fmirtex", "312m", "lid", "dash", "shift", "312body", "cpit"].iter().any(|k| t.contains(k))
        || matches!(t.as_str(), "fehand" | "brhand" | "bmhand" | "eahand" | "cohand" | "handho" | "frarm" | "frarm2" | "frarm3" | "honarms" | "t1garm2" | "t1ghn3" | "t81hn3" | "t81arms")
}

pub fn is_own_steering_wheel(tex: &str) -> bool {
    let t = tex.to_lowercase();
    t.ends_with("ster") || t.ends_with("stlog")
        || matches!(t.as_str(), "cteerh2" | "csterlo" | "fsteer2" | "fsterlog" | "rteerh2" | "rsterlo" | "sterbrm" | "esterh1" | "esterlo" | "steerhh" | "cteerl2" | "fsteer1" | "rteerl2" | "steerl3" | "esterl1")
}

pub fn wheel_tint(car: &str) -> [f32; 3] { if car == "Lotus" { [0.17, 0.17, 0.19] } else { [0.12, 0.12, 0.13] } }

pub fn cache_dir() -> PathBuf {
    if let Ok(d) = std::env::var("RACER_VIEW_CACHE") { return PathBuf::from(d); }
    let base = std::env::var("XDG_CACHE_HOME").map(PathBuf::from).or_else(|_| std::env::var("HOME").map(|h| PathBuf::from(h).join(".cache"))).unwrap_or_else(|_| std::env::temp_dir());
    base.join("racer_view")
}

pub fn exterior_fix(folder: &str) -> (&'static [&'static str], [f64; 3]) {
    if std::env::var_os("RV_EXTERIOR_FIX").is_some_and(|v| v == "0") { return (&[], [0.0; 3]); }
    match folder.rsplit(['/', '\\']).next().unwrap_or("").to_ascii_lowercase().as_str() {
        "c07" => (&["MSckPit"], [-0.40, 0.0, 0.01]),
        "murasama" => (&["mockpit"], [0.0; 3]),
        "caserati" => (&["cackpit"], [0.0; 3]),
        _ => (&[], [0.0; 3]),
    }
}

pub fn load_car(data_root: &Path, cache: &Path, spec: &CarSpec) -> Result<CarModel, String> {
    let view = match spec.view {
        Some(v) => PathBuf::from(v),
        None => racer_data::carset::folder_view(&data_root.join("cars").join(spec.folder), cache)?,
    };
    let mut wrapper = None;
    if let Ok(rd) = std::fs::read_dir(&view) {
        let want = format!("{}.3do", spec.wrapper);
        for e in rd.flatten() { if e.file_name().to_string_lossy().to_lowercase() == want { wrapper = Some(e.path()); } }
    }
    let wrapper = wrapper.ok_or_else(|| format!("{}: no {}.3do", view.display(), spec.wrapper))?;
    let (skip, park) = exterior_fix(spec.folder);
    let parsed = parse_3do(&wrapper, &ParseOpts { env: racer_data::parse3do::EnvOpts { skip_ext: skip.iter().map(|s| s.to_string()).collect(), park_offset: park, ..Default::default() }, ..ParseOpts::default() })?;
    let mut wheels: Vec<Vec<Part>> = Vec::new();
    let mut wheeltex: Vec<String> = Vec::new();
    for corner in ["lf", "rf", "lr", "rr"] {
        let mut found = None;
        if let Ok(rd) = std::fs::read_dir(&view) {
            for e in rd.flatten() {
                let n = e.file_name().to_string_lossy().to_lowercase();
                if let Some(h) = n.strip_suffix(&format!("{corner}tire0.3do")) { if (1..=3).contains(&h.len()) && h.bytes().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit()) { found = Some(e.path()); } }
            }
        }
        let parts = match found.and_then(|p| parse_3do(&p, &ParseOpts::default()).ok()) {
            Some(w) => extract(&w.mesh, &Opts { track: false, paint_lift: 0.0, ..Default::default() }),
            None => vec![],
        };
        for p in &parts { if !p.tex.is_empty() && !wheeltex.contains(&p.tex) { wheeltex.push(p.tex.clone()); } }
        wheels.push(parts);
    }
    let mut exclude: Vec<String> = vec!["ltraymap".into(), "lshad".into()];
    if spec.lotus { exclude = LOTUS_EXCLUDE.iter().map(|s| s.to_string()).collect(); } else { exclude.extend(SLEEVE_TEX.iter().map(|s| s.to_string())); }
    if !spec.lotus { exclude.extend(wheeltex.iter().cloned()); }
    let o = Opts {
        track: false, exclude, maxlat: 0.85, drop_green: true,
        exclude_groups: if spec.lotus { LOTUS_EXCLUDE_GROUPS.to_vec() } else { vec![] },
        skip_ptypes: if spec.lotus { vec![] } else { vec![0x81D] },
        drop_unbound: !spec.lotus, livery: spec.wrapper.to_string(), paint_lift: 0.0, planar_livery: true, ..Default::default()
    };
    let mut o = o;
    if !spec.lotus { o.exclude_groups = crate::carextras::parked_groups(spec.name); }
    let helm_names: Vec<String> = if !spec.lotus && spec.folder.starts_with("1967-X") {
        let mut v: Vec<String> = Vec::new();
        for t in &parsed.mesh.tris { let l = t.tex.to_lowercase(); if is_skin_name(&l, "helm") && !v.contains(&t.tex) { v.push(t.tex.clone()); } }
        v
    } else { vec![] };
    let face_names: Vec<String> = if helm_names.is_empty() { vec![] } else {
        let mut v: Vec<String> = Vec::new();
        for t in &parsed.mesh.tris { let l = t.tex.to_lowercase(); if is_skin_name(&l, "face") && !v.contains(&t.tex) { v.push(t.tex.clone()); } }
        v
    };
    let helm_cap = if helm_names.is_empty() { None } else {
        let cap = extract(&parsed.mesh, &Opts { track: false, only: vec![helm_names[0].clone()], maxlat: 0.95, exclude: vec![], paint_lift: 0.0, ..Default::default() });
        let (mut cx, mut cy) = (f32::MIN, f32::MIN);
        for p in &cap { for v in &p.pos { cx = cx.max(v[0]); cy = cy.max(v[1]); } }
        (cx > f32::MIN).then_some((cx, cy))
    };
    if helm_cap.is_some() { o.exclude.extend(helm_names.iter().cloned()); o.exclude.extend(face_names.iter().cloned()); }
    let mut body = extract(&parsed.mesh, &o);
    if !spec.lotus {
        let mut ao = o.clone();
        ao.exclude = vec![]; ao.drop_unbound = false; ao.exclude_groups = crate::carextras::parked_groups(spec.name);
        ao.only = crate::carextras::HAND_NAMES.iter().map(|s| s.to_string()).collect();
        body.extend(extract(&parsed.mesh, &ao));
        ao.only = crate::carextras::ARM_NAMES.iter().map(|s| s.to_string()).collect();
        body.extend(crate::carextras::lay_arms(&extract(&parsed.mesh, &ao)));
        if let Some((cx, cy)) = helm_cap {
            let lotus_view = racer_data::carset::folder_view(&data_root.join("cars").join("cars67/lotus"), cache).ok();
            let hm = [Some(view.clone()), lotus_view].into_iter().flatten().find_map(|d| std::fs::read_dir(&d).ok().and_then(|rd| rd.flatten().map(|e| e.path()).find(|p| p.file_name().unwrap().to_string_lossy().to_lowercase() == "helmeg.3do")));
            if let Some(h) = hm.and_then(|p| parse_3do(&p, &ParseOpts::default()).ok()) {
                let mut parts = extract(&h.mesh, &Opts { track: false, maxlat: 0.95, exclude: vec![], paint_lift: 0.0, ..Default::default() });
                for p in parts.iter_mut() {
                    if p.tex.is_empty() { p.tex = helm_names[0].clone(); for c in p.col.iter_mut() { *c = [1.0; 3]; } }
                    for v in p.pos.iter_mut() { v[0] += cx - 0.17; v[1] += cy - 0.14; }
                }
                body.extend(parts);
            }
        }
    }
    let mut ears: Vec<Part> = Vec::new();
    if spec.lotus {
        for p in body.iter_mut().filter(|p| p.tex.is_empty() || p.tex.eq_ignore_ascii_case("lotd")) {
            let mut keep = Part { tex: p.tex.clone(), ..Default::default() };
            let mut ear = Part { tex: p.tex.clone(), ..Default::default() };
            for t in 0..p.pos.len() / 3 {
                let r = 3 * t..3 * t + 3;
                let c = |k: usize| (p.pos[r.start][k] + p.pos[r.start + 1][k] + p.pos[r.start + 2][k]) / 3.0;
                let (cx, cy, cz) = (c(0), c(1), c(2).abs());
                let dark = !p.tex.is_empty() || p.col[r.clone()].iter().all(|v| v[0].max(v[1]).max(v[2]) < 0.2);
                let dst = if dark && 0.50 < cx && cx < 0.85 && cz > 0.20 && 0.20 < cy && cy < 0.36 { &mut ear } else { &mut keep };
                for i in r { dst.pos.push(p.pos[i]); dst.nrm.push(p.nrm[i]); dst.uv.push(p.uv[i]); dst.col.push(p.col[i]); }
            }
            *p = keep;
            if !ear.pos.is_empty() { ears.push(ear); }
        }
    }
    let driver = if spec.lotus {
        ears.into_iter().chain(extract(&parsed.mesh, &Opts { track: false, only: DRIVER_TEX.iter().map(|s| s.to_string()).collect(), maxlat: 0.95, exclude: vec![], exclude_groups: LOTUS_EXCLUDE_GROUPS.to_vec(), paint_lift: 0.0, ..Default::default() })).collect()
    } else { vec![] };
    let mut tyre_count: std::collections::HashMap<&str, usize> = Default::default();
    for p in wheels.iter().flatten() { *tyre_count.entry(p.tex.as_str()).or_default() += p.pos.len() / 3; }
    let mut big: Vec<(&str, usize)> = tyre_count.into_iter().filter(|(t, _)| !t.is_empty()).collect();
    big.sort_by_key(|(t, n)| (std::cmp::Reverse(*n), *t));
    let tyre_tex: Vec<&str> = big.iter().take(2).map(|(t, _)| *t).collect();
    let mut wheelspec = WHEELS;
    let mut off = [0.0f32; 3];
    let bare = std::fs::read_dir(&view).ok().and_then(|rd| {
        let want = format!("{}.3do", spec.folder.rsplit('/').next().unwrap_or("").to_lowercase());
        rd.flatten().map(|e| e.path()).find(|p| p.file_name().unwrap().to_string_lossy().to_lowercase() == want)
    }).and_then(|p| parse_3do(&p, &ParseOpts::default()).ok());
    let hub = bare.as_ref().and_then(|b| hubs(&b.mesh.tris, &tyre_tex));
    if spec.lotus {
        off = [-0.55, 0.30, 0.0];
        wheelspec = [(0.98, -0.76, true, 0.31, 0.12), (0.98, 0.76, true, 0.31, 0.12), (-1.43, -0.77, false, 0.34, 0.17), (-1.43, 0.77, false, 0.34, 0.17)];
    } else if let Some(h) = hub {
        let hw = |k: usize| wheels[k].iter().flat_map(|p| p.pos.iter()).map(|v| v[2].abs()).fold(0.0f32, f32::max);
        let hwf = hw(0).max(0.1);
        let hwr = hw(2).max(0.1);
        off = [1.02 - h.front_x, h.front_r - h.z_front, 0.0];
        let (htf, htr) = bare.as_ref().and_then(|b| mesh_half_tracks(&b.mesh.tris)).map_or((-h.half_track_f, -h.half_track_r), |(f, r)| (f, r));
        let (htf, htr) = (-htf.abs(), -htr.abs());
        wheelspec = [
            (h.front_x + off[0], htf, true, h.front_r, hwf), (h.front_x + off[0], -htf, true, h.front_r, hwf),
            (h.rear_x + off[0], htr, false, h.rear_r, hwr), (h.rear_x + off[0], -htr, false, h.rear_r, hwr),
        ];
    } else if !body.is_empty() {
        let (mut xlo, mut xhi, mut ylo) = (f32::INFINITY, f32::NEG_INFINITY, f32::INFINITY);
        for p in &body { for v in &p.pos { xlo = xlo.min(v[0]); xhi = xhi.max(v[0]); ylo = ylo.min(v[1]); } }
        off = [(WHEELS[0].0 + WHEELS[2].0) / 2.0 - (xlo + xhi) / 2.0, BODY_FLOOR - ylo, 0.0];
    }
    let mut driver = driver;
    if spec.lotus {
        let ws = wheelspec;
        body.extend(crate::carextras::running_gear((ws[0].0, ws[0].1, ws[0].3), (ws[2].0, ws[2].1, ws[2].3), off));
        let pipe_src = bare.as_ref().map(|b| &b.mesh).unwrap_or(&parsed.mesh);
        let raw = extract(pipe_src, &Opts { track: false, only: vec!["pipe3".into()], maxlat: 0.9, exclude: vec![], paint_lift: 0.0, ..Default::default() });
        body.extend(crate::carextras::pipes(&raw));
        let helm = std::fs::read_dir(&view).ok().and_then(|rd| rd.flatten().map(|e| e.path()).find(|p| p.file_name().unwrap().to_string_lossy().to_lowercase() == "helmeg.3do"));
        if let Some(h) = helm.and_then(|p| parse_3do(&p, &ParseOpts::default()).ok()) {
            driver.extend(crate::carextras::helmet(extract(&h.mesh, &Opts { track: false, maxlat: 0.95, exclude: vec![], paint_lift: 0.0, ..Default::default() }), crate::carextras::HELMET_TEX));
        }
    }
    if spec.lotus && std::env::var_os("RV_HEADBOX_OFF").is_none() {
        let e = crate::teamcockpit::viewpoint("Lotus").eye;
        for p in body.iter_mut() {
            let (mut keep, mut head) = (Part { tex: p.tex.clone(), ..Default::default() }, Part { tex: p.tex.clone(), ..Default::default() });
            for t in 0..p.pos.len() / 3 {
                let r = 3 * t..3 * t + 3;
                let dst = if crate::teamcockpit::in_head(&p.pos[r.clone()], e) { &mut head } else { &mut keep };
                for i in r { dst.pos.push(p.pos[i]); dst.nrm.push(p.nrm[i]); dst.uv.push(p.uv[i]); dst.col.push(p.col[i]); }
            }
            if !head.pos.is_empty() { *p = keep; driver.push(head); }
        }
        body.retain(|p| !p.pos.is_empty());
    }
    if !spec.lotus && !crate::carextras::parked_groups(spec.name).is_empty() { body.push(crate::carextras::ai_axles(&wheelspec, off)); }
    let tx = crate::folder::Folder::open(&view)?;
    if !spec.lotus && tx.texture("axlelot").is_none() {
        if let Some(t) = crate::folder::Folder::open(&data_root.join("cars").join("cars67/lotus")).ok().and_then(|f| f.texture("axlelot")) { tx.lend("axlelot", t); }
    }
    let suit_arms = if spec.lotus { suit_sleeves(data_root) } else { None };
    let interior = spec.lotus.then(|| crate::interior::load_interior(&parsed.mesh));
    Ok(CarModel { name: spec.name.to_string(), body, driver, wheels, body_off: off, interior, wheelspec, textures: tx, suit_arms })
}

fn suit_sleeves(data_root: &Path) -> Option<std::rc::Rc<crate::mip::Rgba>> {
    let sets = data_root.join("cars").join("cars67");
    for set in std::fs::read_dir(&sets).ok()?.flatten() {
        let Ok(inner) = std::fs::read_dir(set.path()) else { continue };
        for suit in inner.flatten() {
            if !suit.file_name().to_string_lossy().to_lowercase().contains("16-bit") { continue; }
            if let Ok(f) = crate::folder::Folder::open(&suit.path().join("lotus")) { if let Some(t) = f.texture("lotarms") { return Some(t); } }
        }
    }
    None
}

pub fn mesh_half_tracks(tris: &[racer_data::parse3do::Tri]) -> Option<(f32, f32)> {
    let mut acc: std::collections::BTreeMap<(&str, bool), Vec<[f32; 3]>> = Default::default();
    for t in tris { for p in &t.p { acc.entry((t.tex.as_str(), p[1] >= 0.0)).or_default().push(*p); } }
    let mut hubs: Vec<(f64, f64, f64, f64)> = vec![];
    let ext = |v: &[&[f32; 3]], k: usize| v.iter().fold((f32::INFINITY, f32::NEG_INFINITY), |a, p| (a.0.min(p[k]), a.1.max(p[k])));
    for ((_, _), ps) in &acc {
        if ps.len() < 30 { continue; }
        let all: Vec<&[f32; 3]> = ps.iter().collect();
        let (xl, xh) = ext(&all, 0); let (zl, zh) = ext(&all, 2); let (yl, yh) = ext(&all, 1);
        let cy = ps.iter().map(|p| p[1] as f64).sum::<f64>() / ps.len() as f64;
        if !((0.5..=0.8).contains(&(zh - zl)) && yh - yl <= 0.45 && cy.abs() >= 0.45) { continue; }
        let cx = ps.iter().map(|p| p[0] as f64).sum::<f64>() / ps.len() as f64;
        let groups: Vec<Vec<&[f32; 3]>> = if xh - xl <= 0.8 { vec![all] } else {
            vec![ps.iter().filter(|p| p[0] as f64 >= cx).collect(), ps.iter().filter(|p| (p[0] as f64) < cx).collect()] };
        for q in groups {
            if q.len() < 15 { continue; }
            let (qxl, qxh) = ext(&q, 0);
            if qxh - qxl > 0.8 { continue; }
            let (lo, hi) = q.iter().fold((f32::INFINITY, f32::NEG_INFINITY), |a, p| (a.0.min(p[1].abs()), a.1.max(p[1].abs())));
            hubs.push((q.iter().map(|p| p[0] as f64).sum::<f64>() / q.len() as f64, q.len() as f64, lo as f64, hi as f64));
        }
    }
    if hubs.len() < 4 { return None; }
    let wsum: f64 = hubs.iter().map(|h| h.1).sum();
    let xm = hubs.iter().map(|h| h.0 * h.1).sum::<f64>() / wsum;
    let mid = |sel: Vec<&(f64, f64, f64, f64)>| (sel.iter().map(|h| h.2).fold(f64::INFINITY, f64::min) + sel.iter().map(|h| h.3).fold(f64::NEG_INFINITY, f64::max)) / 2.0;
    let front: Vec<_> = hubs.iter().filter(|h| h.0 >= xm).collect();
    let rear: Vec<_> = hubs.iter().filter(|h| h.0 < xm).collect();
    if front.is_empty() || rear.is_empty() { return None; }
    Some((mid(front) as f32, mid(rear) as f32))
}

pub struct Hubs { pub front_x: f32, pub rear_x: f32, pub half_track_f: f32, pub half_track_r: f32, pub front_r: f32, pub rear_r: f32, pub z_front: f32 }

pub fn hubs(tris: &[racer_data::parse3do::Tri], tyre_tex: &[&str]) -> Option<Hubs> {
    let sel: Vec<&racer_data::parse3do::Tri> = tris.iter().filter(|t| tyre_tex.contains(&t.tex.as_str())).collect();
    if sel.len() < 40 { return None; }
    let xs: Vec<f32> = sel.iter().flat_map(|t| t.p.iter().map(|p| p[0])).collect();
    let xmid = (xs.iter().cloned().fold(f32::INFINITY, f32::min) + xs.iter().cloned().fold(f32::NEG_INFINITY, f32::max)) / 2.0;
    let mut bx = [[f32::INFINITY, f32::NEG_INFINITY, f32::INFINITY, f32::NEG_INFINITY, f32::INFINITY, f32::NEG_INFINITY]; 4];
    for t in &sel {
        let c = [(t.p[0][0] + t.p[1][0] + t.p[2][0]) / 3.0, (t.p[0][1] + t.p[1][1] + t.p[2][1]) / 3.0];
        let q = (if c[0] > xmid { 0 } else { 2 }) + (if c[1] > 0.0 { 0 } else { 1 });
        for p in &t.p { for k in 0..3 { bx[q][2 * k] = bx[q][2 * k].min(p[k]); bx[q][2 * k + 1] = bx[q][2 * k + 1].max(p[k]); } }
    }
    if bx.iter().any(|b| !b[0].is_finite()) { return None; }
    let c = |q: usize, k: usize| (bx[q][2 * k] + bx[q][2 * k + 1]) / 2.0;
    let r = |q: usize| (bx[q][5] - bx[q][4]) / 2.0;
    Some(Hubs {
        front_x: (c(0, 0) + c(1, 0)) / 2.0, rear_x: (c(2, 0) + c(3, 0)) / 2.0,
        half_track_f: -(c(0, 1) - c(1, 1)) / 2.0, half_track_r: -(c(2, 1) - c(3, 1)) / 2.0,
        front_r: (r(0) + r(1)) / 2.0, rear_r: (r(2) + r(3)) / 2.0, z_front: (c(0, 2) + c(1, 2)) / 2.0,
    })
}

pub fn wheel_mesh(r: f32, hw: f32) -> (Vec<[f32; 3]>, Vec<[f32; 3]>, Vec<[f32; 3]>) {
    let (mut pos, mut nrm, mut col) = (vec![], vec![], vec![]);
    let seg = 24;
    let (tyre, rim) = ([0.06f32, 0.06, 0.07], [0.20f32, 0.21, 0.24]);
    let mut tri = |p: [[f32; 3]; 3], n: [[f32; 3]; 3], c: [f32; 3]| { for i in 0..3 { pos.push(p[i]); nrm.push(n[i]); col.push(c); } };
    for i in 0..seg {
        let (a0, a1) = (std::f32::consts::TAU * i as f32 / seg as f32, std::f32::consts::TAU * (i + 1) as f32 / seg as f32);
        for (rr, c) in [(r, tyre), (r * 0.55, rim)] {
            let (x0, y0, x1, y1) = (rr * a0.cos(), rr * a0.sin(), rr * a1.cos(), rr * a1.sin());
            let (n0, n1) = ([a0.cos(), a0.sin(), 0.0], [a1.cos(), a1.sin(), 0.0]);
            tri([[x0, y0, -hw], [x1, y1, -hw], [x1, y1, hw]], [n0, n1, n1], c);
            tri([[x0, y0, -hw], [x1, y1, hw], [x0, y0, hw]], [n0, n1, n0], c);
            for z in [hw, -hw] {
                let nz = [0.0, 0.0, z.signum()];
                tri([[0.0, 0.0, z], [x0, y0, z], [x1, y1, z]], [nz; 3], c);
            }
        }
    }
    (pos, nrm, col)
}

#[cfg(test)]
mod tests {
    #[test]
    fn the_field_is_every_chassis_but_yours_in_pace_order() {
        let _turn = racer_data::names::test_switch();
        let e = super::entrants("ferrari", 6);
        assert_eq!(e.you.name, "Ferrari");
        assert_eq!(e.field.iter().map(|c| c.name).collect::<Vec<_>>(), ["Lotus", "Eagle", "Brabham", "Cooper", "Honda", "BRM"]);
        racer_data::names::force_mode(Some(racer_data::names::Names::Fictional));
        assert_eq!(super::entrants("ferrari", 6).drivers, ["J Clarkin", "D Gurnley", "J Brabbin", "J Bonnevik", "J Surtell", "J Stewell"]);
        racer_data::names::force_mode(Some(racer_data::names::Names::Off));
        assert_eq!(super::entrants("ferrari", 6).drivers, ["Driver 1 (Lotus)", "Driver 2 (Eagle)", "Driver 3 (Brabham)", "Driver 4 (Cooper)", "Driver 5 (Honda)", "Driver 6 (BRM)"]);
        let d = super::entrants("nonsense", 8);
        assert_eq!(d.you.name, "Lotus");
        assert_eq!(d.drivers[0], "Driver 1 (Eagle)");
        racer_data::names::force_mode(None);
        assert_eq!(d.field[6].name, "Eagle");
        assert_eq!(super::FIELD.iter().map(|c| c.name).collect::<Vec<_>>(), super::entrants("Lotus", 6).field.iter().map(|c| c.name).collect::<Vec<_>>());
    }

    use super::*;
    #[test]
    fn wheel_is_closed_and_round() {
        let (p, n, c) = wheel_mesh(0.3, 0.2);
        assert_eq!(p.len(), n.len());
        assert_eq!(p.len(), c.len());
        assert_eq!(p.len() % 3, 0);
        let rmax = p.iter().map(|v| (v[0] * v[0] + v[1] * v[1]).sqrt()).fold(0.0f32, f32::max);
        assert!((rmax - 0.3).abs() < 1e-4);
    }
}

#[cfg(test)]
mod tests55 {
    use super::*;
    #[test]
    fn the_1955_keys_are_recognised() {
        assert!(is_key55("55s0") && is_key55(" 55S8 ") && !is_key55("Lotus") && !is_key55("55s") && !is_key55("55sx"));
        assert!(is_driver_part("MOWcPit") && is_driver_part("MOWdash") && !is_driver_part("fan14a"));
    }
    #[test]
    fn the_1955_grid_comes_from_the_car_set_rows() {
        let root = std::path::PathBuf::from(std::env::var("HOME").unwrap_or_default()).join("sgw/SAT/jrpkg/data/gamedata");
        if !root.join("Mods/GEM+/classic55.cst").exists() { return; }
        let cache = std::env::temp_dir().join(format!("racer_view_x55_{}", std::process::id()));
        let _turn = racer_data::names::test_switch();
        racer_data::names::force_mode(Some(racer_data::names::Names::Fictional));
        let e = entrants_in(&root, &cache, "55s6", 8).unwrap();
        assert!(e.drivers.iter().all(|d| !d.starts_with("Driver ") && !d.is_empty()), "{:?}", e.drivers);
        racer_data::names::force_mode(Some(racer_data::names::Names::Off));
        let e = entrants_in(&root, &cache, "55s6", 8).unwrap();
        racer_data::names::force_mode(None);
        assert_eq!(e.field.len(), 8);
        assert!(e.drivers.iter().enumerate().all(|(i, d)| d.starts_with(&format!("Driver {} (", i + 1))), "{:?}", e.drivers);
        assert!(e.you.view.is_some() && !e.you.lotus);
        assert_eq!(entrants_in(&root, &cache, "55s0", 3).unwrap().field.len(), 3);
        assert!(entrants_in(&root, &cache, "Eagle", 6).unwrap().you.name == "Eagle", "the 1967 grid is untouched");
        let _ = std::fs::remove_dir_all(cache);
    }
}

#[cfg(test)]
mod fix_tests {
    use super::*;
    fn root(tag: &str) -> Option<(std::path::PathBuf, std::path::PathBuf)> {
        let root = std::path::PathBuf::from(std::env::var("HOME").unwrap_or_default()).join("sgw/SAT/jrpkg/data/gamedata");
        if !root.join("cars/1967-X/c26").exists() { return None; }
        let cache = std::env::temp_dir().join(format!("racer_view_fix_{tag}_{}", std::process::id()));
        std::fs::create_dir_all(&cache).ok();
        Some((root, cache))
    }
    #[test]
    fn the_hubs_sit_at_julias_half_tracks() {
        let Some((root, cache)) = root("hubs") else { return };
        let julia: [(&str, f32, f32); 7] = [("Lotus", 0.76, 0.77), ("Eagle", 0.76, 0.76), ("Ferrari", 0.775, 0.77), ("Brabham", 0.675, 0.705), ("Cooper", 0.75, 0.73), ("Honda", 0.73, 0.72), ("BRM", 0.75, 0.76)];
        for (spec, _) in ALL.iter() {
            let (_, jf, jr) = julia.iter().find(|j| j.0 == spec.name).unwrap();
            let m = load_car(&root, &cache, spec).unwrap();
            let w = m.wheelspec;
            assert!((w[0].1.abs() - jf).abs() < 0.015 && (w[1].1.abs() - jf).abs() < 0.015, "{} front {:?} vs {jf}", spec.name, (w[0].1, w[1].1));
            assert!((w[2].1.abs() - jr).abs() < 0.015 && (w[3].1.abs() - jr).abs() < 0.015, "{} rear {:?} vs {jr}", spec.name, (w[2].1, w[3].1));
            assert!(w[0].1 < 0.0 && w[1].1 > 0.0 && w[2].1 < 0.0 && w[3].1 > 0.0, "{}: left wheels at -z", spec.name);
        }
        let _ = std::fs::remove_dir_all(cache);
    }
    #[test]
    fn the_1955_hubs_sit_at_julias_half_tracks() {
        let Some((root, cache)) = root("hubs55") else { return };
        if !root.join("Mods/GEM+/classic55.cst").exists() { return; }
        let e = entrants_in(&root, &cache, "55s0", 8).unwrap();
        let julia = [(0.65f32, 0.62f32), (0.57, 0.62), (0.65, 0.62), (0.65, 0.62), (0.64, 0.62), (0.68, 0.68), (0.63, 0.63)];
        for (i, spec) in std::iter::once(&e.you).chain(e.field.iter()).take(7).enumerate() {
            let m = load_car(&root, &cache, spec).unwrap();
            let w = m.wheelspec;
            assert!((w[0].1.abs() - julia[i].0).abs() < 0.015 && (w[1].1.abs() - julia[i].0).abs() < 0.015, "55s{i} front {:?} vs {}", (w[0].1, w[1].1), julia[i].0);
            assert!((w[2].1.abs() - julia[i].1).abs() < 0.015 && (w[3].1.abs() - julia[i].1).abs() < 0.015, "55s{i} rear {:?} vs {}", (w[2].1, w[3].1), julia[i].1);
        }
        let _ = std::fs::remove_dir_all(cache);
    }
    #[test]
    fn every_chassis_parks_the_rear_halves_julia_parks() {
        use crate::carextras::parked_groups as pg;
        assert_eq!(pg("Ferrari"), vec![25992, 35864]);
        assert_eq!(pg("Brabham"), vec![34672, 50040]);
        assert_eq!(pg("Honda"), vec![24724, 33472]);
        assert_eq!(pg("Eagle"), vec![29108, 39200]);
        assert_eq!(pg("Cooper"), vec![30048, 41624]);
        assert!(pg("BRM").is_empty());
    }
    fn fore_aft_copies(body: &[Part]) -> (i64, usize) {
        let mut shape: std::collections::HashMap<Vec<i64>, Vec<[i64; 3]>> = Default::default();
        for p in body {
            for tr in p.pos.chunks_exact(3) {
                let mut v: Vec<[i64; 3]> = tr.iter().map(|q| [(q[0] * 1000.0).round() as i64, (q[1] * 1000.0).round() as i64, (q[2] * 1000.0).round() as i64]).collect();
                v.sort();
                shape.entry(v.iter().flat_map(|q| [q[0] - v[0][0], q[1] - v[0][1], q[2] - v[0][2]]).collect()).or_default().push(v[0]);
            }
        }
        let mut off: std::collections::HashMap<i64, usize> = Default::default();
        for at in shape.values().filter(|a| (2..=40).contains(&a.len())) {
            for (i, a) in at.iter().enumerate() {
                for b in &at[i + 1..] {
                    let d = [b[0] - a[0], b[1] - a[1], b[2] - a[2]];
                    if d[0].abs() >= 20 && d[1].abs() < 5 && d[2].abs() < 5 { *off.entry(d[0].abs()).or_default() += 1; }
                }
            }
        }
        off.into_iter().max_by_key(|(d, n)| (*n, *d)).unwrap_or((0, 0))
    }
    #[test]
    fn no_1955_exterior_holds_a_moved_copy_of_its_body() {
        let Some((root, cache)) = root("copies55") else { return };
        if !root.join("Mods/GEM+/classic55.cst").exists() { return; }
        let e = entrants_in(&root, &cache, "55s0", 8).unwrap();
        let specs: Vec<&CarSpec> = std::iter::once(&e.you).chain(e.field.iter()).collect();
        assert_eq!(specs.len(), 9);
        for spec in specs {
            let m = load_car(&root, &cache, spec).unwrap();
            let (d, n) = fore_aft_copies(&m.body);
            assert!(n < 40, "{} ({}): {n} triangle pairs moved {d} mm fore-aft", spec.name, spec.folder);
        }
        let _ = std::fs::remove_dir_all(cache);
    }
    #[test]
    fn the_w196_sl_exterior_is_one_body() {
        let Some((root, cache)) = root("w196sl") else { return };
        if !root.join("Mods/GEM+/classic55.cst").exists() { return; }
        let e = entrants_in(&root, &cache, "55s7", 0).unwrap();
        assert_eq!(e.you.folder.rsplit('/').next().unwrap().to_lowercase(), "c07");
        let m = load_car(&root, &cache, &e.you).unwrap();
        let ext = |tex: &str, k: usize| m.body.iter().filter(|p| p.tex.eq_ignore_ascii_case(tex)).flat_map(|p| p.pos.iter().map(move |v| v[k])).fold((f32::INFINITY, f32::NEG_INFINITY), |a, x| (a.0.min(x), a.1.max(x)));
        let glass = ext("MSTglas", 0);
        assert!(glass.1 - glass.0 < 0.10, "two windscreens: glass x {glass:?}");
        let front = m.body.iter().flat_map(|p| p.pos.iter()).map(|v| v[0]).fold(f32::NEG_INFINITY, f32::max);
        assert!(front < 2.20, "body runs to x {front} (the nose ends at 2.15)");
        let (helm, wheel) = (ext("klihelm", 0), ext("steerh2", 0));
        let gap = (wheel.0 + wheel.1) / 2.0 - helm.1;
        assert!(gap > 0.0 && gap < 0.45, "steering wheel {gap} m before the helmet");
        let lever = ext("MSTshift", 0);
        assert!(lever.0 > -0.98 && lever.1 < -0.31, "lever x {lever:?}");
        let _ = std::fs::remove_dir_all(cache);
    }
    #[test]
    fn the_exterior_fix_table_names_three_chassis() {
        assert_eq!(exterior_fix("c07"), (&["MSckPit"][..], [-0.40, 0.0, 0.01]));
        assert_eq!(exterior_fix("cars55/C07").0, &["MSckPit"][..]);
        assert_eq!(exterior_fix("murasama").0, &["mockpit"][..]);
        assert_eq!(exterior_fix("caserati").0, &["cackpit"][..]);
        for f in ["vaserati", "gerrari", "maserati", "ferrari", "lotus", "c08", "cars67/lotus", "1967-X/c06", "1967-X/c26", "1967-X/c09", "1967-X/c20", "1967-X/c28", "1967-X/c17"] {
            assert_eq!(exterior_fix(f), (&[][..], [0.0; 3]), "{f}");
        }
    }
    #[test]
    fn wheels_carry_julias_albedo() {
        assert_eq!(wheel_tint("Lotus"), [0.17, 0.17, 0.19]);
        assert_eq!(wheel_tint("Ferrari"), [0.12, 0.12, 0.13]);
    }
    #[test]
    fn the_ferrari_cockpit_has_one_steering_wheel() {
        let Some((root, cache)) = root("steer") else { return };
        let ferrari = ALL.iter().find(|a| a.0.name == "Ferrari").unwrap().0.clone();
        let m = load_car(&root, &cache, &ferrari).unwrap();
        let wheels: Vec<&Part> = m.body.iter().filter(|p| is_own_steering_wheel(&p.tex)).collect();
        assert!(wheels.iter().any(|p| p.tex == "312ster"), "the body mesh carries its own wheel");
        let shown: Vec<&str> = m.body.iter().filter(|p| !is_driver_part(&p.tex) && !is_own_steering_wheel(&p.tex)).map(|p| p.tex.as_str()).collect();
        assert!(!shown.iter().any(|t| t.ends_with("ster") || t.ends_with("stlog")), "{shown:?}");
        assert!(is_own_steering_wheel("300ster") && is_own_steering_wheel("t1gster") && !is_own_steering_wheel("lotbody") && !is_own_steering_wheel("fbody"));
        let _ = std::fs::remove_dir_all(cache);
    }
}
