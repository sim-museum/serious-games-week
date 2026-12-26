// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use racer_data::setup_text::{setup_doc, setup_text_string};
use racer_telem::dump::fnv;
use racer_telem::reflog::RefLogFile;

fn h(v: &[f64]) -> u64 { let mut b = Vec::new(); for x in v { b.extend_from_slice(&x.to_bits().to_le_bytes()); } fnv(&b) }
fn hx(s: &str) -> String { s.bytes().map(|b| format!("{b:02x}")).collect() }
fn unhx(s: &str) -> String { String::from_utf8((0..s.len() / 2).map(|i| u8::from_str_radix(&s[2 * i..2 * i + 2], 16).unwrap()).collect()).unwrap() }

#[test]
fn reflog_matches_julia() {
    let root = "/home/user/sgw/SAT/jrpkg/data/reference";
    let Ok(want) = std::fs::read_to_string("/home/user/sgw/out/r3-telem/julia_reflog.txt") else { eprintln!("no dump, skipped"); return };
    let mut got = String::new();
    let (mut files, mut probes) = (0, 0);
    let mut cur: Option<RefLogFile> = None;
    for l in want.lines() {
        if let Some(rel) = l.strip_prefix("FILE ") {
            files += 1;
            got.push_str(l); got.push('\n');
            let f = RefLogFile::open(&format!("{root}/{rel}")).unwrap();
            got.push_str(&format!("{} {}\n", f.tick_rate, f.nrows));
            let doc = setup_doc(&f.setup().unwrap()).unwrap();
            got.push_str(&format!("setup {:x}\n", fnv(setup_text_string(&doc, "t").as_bytes())));
            for (sn, es) in f.session().unwrap() {
                got.push_str(&format!("sec {} {}\n", hx(&sn), es.iter().map(|(k, v)| format!("{}={:x}", hx(k), fnv(v.as_bytes()))).collect::<Vec<_>>().join(" ")));
            }
            cur = Some(f);
        } else if let Some(p) = l.strip_prefix("probe ") {
            probes += 1;
            let t: Vec<&str> = p.split(' ').collect();
            let parts: Vec<String> = t[0].split(',').map(unhx).collect();
            let pr: Vec<&str> = parts.iter().map(|s| s.as_str()).collect();
            let sec = if t[1] == "-" { None } else { Some(unhx(t[1])) };
            let v = cur.as_ref().unwrap().session_find(&pr, sec.as_deref()).unwrap();
            got.push_str(&format!("probe {} {} {}\n", t[0], t[1], v.map(|v| format!("{:x}", fnv(v.as_bytes()))).unwrap_or("none".into())));
            if !want.lines().skip_while(|x| *x != l).skip(1).next().is_some_and(|n| n.starts_with("probe ")) {
                let f = cur.as_ref().unwrap();
                for n in f.channels() {
                    let c1 = f.channel(&n, 1).map(|v| h(&v)).unwrap_or(0);
                    let c2 = f.channel(&n, 2).map(|v| h(&v)).unwrap_or(0);
                    got.push_str(&format!("{} {} {:x} {:x} {:x}\n", n, f.channel_rate(&n).unwrap(), h(&f.channel_samples(&n).unwrap()), c1, c2));
                }
            }
        }
    }
    let (gl, wl): (Vec<&str>, Vec<&str>) = (got.lines().collect(), want.lines().collect());
    let diff = gl.iter().zip(wl.iter()).filter(|(a, b)| a != b).count() + gl.len().abs_diff(wl.len());
    eprintln!("REFLOG: {files} files, {probes} session_find probes, {} lines compared, {diff} differ", wl.len());
    assert_eq!(diff, 0);
}
