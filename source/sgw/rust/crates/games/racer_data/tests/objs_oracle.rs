// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use racer_data::{dat, trackobjs::*};
use std::collections::HashSet;
use std::path::PathBuf;

const DATA: &str = "/home/user/sgw/SAT/jrpkg/data/gamedata/tracks";
fn fnv(b: &[u8]) -> String {
    let mut h = 0xcbf29ce484222325u64;
    for &c in b {
        h = (h ^ c as u64).wrapping_mul(0x100000001b3);
    }
    format!("{h:016x}")
}
fn f64b(v: &[f64]) -> Vec<u8> { v.iter().flat_map(|x| x.to_bits().to_le_bytes()).collect() }

#[test]
fn track_objects_match_julia() {
    let o = PathBuf::from(std::env::var("RACER_ORACLE").unwrap_or("/home/user/sgw/out/r3-data/oracle".into())).join("objs.jsonl");
    let Ok(theirs) = std::fs::read_to_string(o) else { eprintln!("no oracle; skipped"); return };
    let mut tl = theirs.lines();
    let (mut n, mut bad) = (0, 0);
    for tr in ["zandvort", "watglen", "monza", "rouen", "nurburg", "spa67"] {
        let dir = PathBuf::from(DATA).join(tr);
        let datp = std::fs::read_dir(&dir).unwrap().map(|e| e.unwrap().path()).find(|p| p.file_name().unwrap().to_string_lossy().to_lowercase() == format!("{tr}.dat")).unwrap();
        let d = dat::parse_dat(&datp, false).unwrap();
        let b = d.file(format!("{tr}.3do").as_bytes()).unwrap();
        let mut names: Vec<String> = d.entries.keys().filter(|k| k.ends_with(b".3do")).map(|k| String::from_utf8_lossy(&k[..k.len() - 4]).into_owned()).collect();
        names.sort();
        let all: HashSet<String> = names.iter().cloned().collect();
        let sub: HashSet<String> = names.iter().step_by(2).cloned().collect();
        let sv = segment_visibility(b, false);
        let cells = object_cells(b);
        let mut vb = vec![];
        for (k, v) in &sv.vis { vb.extend((*k as i64).to_le_bytes()); vb.extend(v.iter().map(|&x| x as u8)); }
        let mut bb = vec![];
        for (k, v) in &sv.bands { bb.extend((*k as i64).to_le_bytes()); for e in v { bb.extend(e.iter().map(|&x| x as u8)); } }
        let (mut cb, mut np) = (vec![], 0);
        for (k, (z, l)) in &cells {
            cb.extend((*k as i64).to_le_bytes());
            cb.extend(f64b(&[*z]));
            cb.extend((l.len() as i64).to_le_bytes());
            np += l.len();
            for pl in l { for q in pl { cb.extend(f64b(q)); } }
        }
        let objs = |nm: &HashSet<String>| -> String {
            let v = trackside_objects(b, nm);
            let mut ob = vec![];
            for o in &v { ob.extend(o.name.as_bytes()); ob.push(0); ob.extend(f64b(&[o.x, o.y, o.z, o.yaw, o.scale, o.pitch, o.roll])); ob.extend(o.node.to_le_bytes()); }
            format!("{{\"n\":{},\"h\":\"{}\"}}", v.len(), fnv(&ob))
        };
        let plc = classic_placements(b).unwrap();
        let mut pb = vec![];
        for (nm, t) in &plc { pb.extend(nm.as_bytes()); pb.push(0); pb.extend(f64b(t)); }
        let line = format!("{{\"track\":\"{tr}\",\"segs\":{{\"n\":{},\"h\":\"{}\"}},\"vis\":{{\"n\":{},\"h\":\"{}\"}},\"bands\":{{\"n\":{},\"h\":\"{}\"}},\"cells\":{{\"n\":{},\"planes\":{np},\"h\":\"{}\"}},\"obj_all\":{},\"obj_sub\":{},\"plc\":{{\"n\":{},\"h\":\"{}\"}}}}",
            sv.segs.len(), fnv(&f64b(&sv.segs)), sv.vis.len(), fnv(&vb), sv.bands.len(), fnv(&bb), cells.len(), fnv(&cb), objs(&all), objs(&sub), plc.len(), fnv(&pb));
        let t = tl.next().unwrap();
        n += 1;
        if line != t {
            bad += 1;
            eprintln!("{tr} MISMATCH\n ours  {line}\n julia {t}");
        } else {
            eprintln!("{tr}: identical");
        }
    }
    eprintln!("objs: compared {n} tracks, {bad} mismatches");
    assert_eq!(bad, 0);
}
