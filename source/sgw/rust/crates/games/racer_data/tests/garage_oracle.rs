// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use racer_data::dump::{jb, jss, paramsjson};
use racer_data::garage::*;
use racer_data::setup_text as st;
use std::path::PathBuf;

fn oracle() -> Option<PathBuf> {
    let p = PathBuf::from(std::env::var("RACER_ORACLE").unwrap_or("/home/user/sgw/out/r3-data/oracle".into())).join("garage.jsonl");
    p.exists().then_some(p)
}
const DATA: &str = "/home/user/sgw/SAT/jrpkg/data";
const UROOT: &str = "/home/user/sgw/SAT/jrpkg/userstate/config/juliaRacer/garage";

fn jl(v: Vec<String>) -> String {
    format!("[{}]", v.join(","))
}
fn jf(v: &[f64]) -> String {
    jl(v.iter().map(|x| jb(*x)).collect())
}
fn ji(v: &[i64]) -> String {
    jl(v.iter().map(|x| x.to_string()).collect())
}
fn knobsjson(k: &Knobs) -> String {
    jl(vec![jf(&k.perch), jf(&k.spring), jf(&k.packer), jf(&k.camber), jf(&k.pressure), ji(&k.bump), ji(&k.rebound), jb(k.toe_front), jb(k.toe_rear),
        jb(k.farb_dia), jss(&k.farb_arm), jb(k.rarb_dia), jss(&k.rarb_arm), jb(k.fuel), jb(k.brake_bias), jb(k.steering_ratio), jb(k.final_drive),
        jf(&k.gears), k.diff_plates.to_string(), jb(k.diff_preload), jb(k.diff_drive), jb(k.diff_coast)])
}
fn derjson(d: &Derived) -> String {
    format!("{{\"cw\":{},\"rh\":{},\"shock\":{},\"smax\":{},\"cam\":{},\"cross\":{},\"toe\":{},\"z\":{},\"roll\":{},\"ok\":{}}}",
        jf(&d.cw), jf(&d.rh), jf(&d.shock), jf(&d.shock_max), jf(&d.camber), jb(d.cross), jb(d.toe_front), jf(&d.z), jb(d.roll_deg), d.ok)
}
fn variant(sp: Option<&st::Params>, k: &Knobs, warp: f64, p: &GarageParams) -> String {
    let r = (|| -> Result<String, String> {
        let d = solve_static(k, p, warp)?;
        let mut s = format!("\"D\":{}", derjson(&d));
        if let Some(sp) = sp {
            let kc = calibrate_session(sp, p)?;
            s += &format!(",\"Kc\":{}", knobsjson(&kc));
            let a = apply_garage(sp, k, None, p)?;
            s += &format!(",\"A\":{}", paramsjson(&a));
            s += &format!(",\"desc\":{}", jss(&describe_derived(&d)?));
            s += &format!(",\"descpp\":{}", jss(&describe_derived_pp(&a)?));
        } else {
            s += &format!(",\"desc\":{}", jss(&describe_derived(&d)?));
        }
        Ok(s)
    })();
    r.unwrap_or("\"err\":true".into())
}

enum J { A(Vec<J>), S(String), I(i64) }
fn parse_j(b: &[u8], i: &mut usize) -> J {
    match b[*i] {
        b'[' => {
            *i += 1;
            let mut v = vec![];
            while b[*i] != b']' {
                v.push(parse_j(b, i));
                if b[*i] == b',' { *i += 1; }
            }
            *i += 1;
            J::A(v)
        }
        b'"' => {
            *i += 1;
            let s = *i;
            while b[*i] != b'"' { *i += 1; }
            *i += 1;
            J::S(String::from_utf8_lossy(&b[s..*i - 1]).into_owned())
        }
        _ => {
            let s = *i;
            while b[*i] != b',' && b[*i] != b']' { *i += 1; }
            J::I(std::str::from_utf8(&b[s..*i]).unwrap().parse().unwrap())
        }
    }
}
fn fl(j: &J) -> f64 { match j { J::S(s) => f64::from_bits(u64::from_str_radix(s, 16).unwrap()), _ => panic!() } }
fn fv(j: &J) -> Vec<f64> { match j { J::A(a) => a.iter().map(fl).collect(), _ => panic!() } }
fn iv(j: &J) -> [i64; 4] { match j { J::A(a) => [0, 1, 2, 3].map(|i| match a[i] { J::I(x) => x, _ => panic!() }), _ => panic!() } }
fn st_(j: &J) -> String { match j { J::S(s) => s.clone(), _ => panic!() } }
fn a4(j: &J) -> [f64; 4] { let v = fv(j); [v[0], v[1], v[2], v[3]] }
fn knobs_of(j: &J) -> Knobs {
    let J::A(a) = j else { panic!() };
    Knobs { perch: a4(&a[0]), spring: a4(&a[1]), packer: a4(&a[2]), camber: a4(&a[3]), pressure: a4(&a[4]), bump: iv(&a[5]), rebound: iv(&a[6]),
        toe_front: fl(&a[7]), toe_rear: fl(&a[8]), farb_dia: fl(&a[9]), farb_arm: st_(&a[10]), rarb_dia: fl(&a[11]), rarb_arm: st_(&a[12]), fuel: fl(&a[13]),
        brake_bias: fl(&a[14]), steering_ratio: fl(&a[15]), final_drive: fl(&a[16]), gears: fv(&a[17]),
        diff_plates: match a[18] { J::I(x) => x, _ => panic!() }, diff_preload: fl(&a[19]), diff_drive: fl(&a[20]), diff_coast: fl(&a[21]) }
}

fn clip(s: &str, i: usize) -> String { s.chars().skip(i.saturating_sub(60)).take(160).collect() }
fn tokens(s: &str) -> (Vec<f64>, String) {
    let (mut v, mut rest) = (vec![], String::new());
    let b = s.as_bytes();
    let mut i = 0;
    while i < b.len() {
        if b[i] == b'"' && i + 18 <= b.len() && b[i + 17] == b'"' && b[i + 1..i + 17].iter().all(|c| c.is_ascii_hexdigit()) {
            v.push(f64::from_bits(u64::from_str_radix(&s[i + 1..i + 17], 16).unwrap()));
            rest.push('#');
            i += 18;
        } else {
            rest.push(b[i] as char);
            i += 1;
        }
    }
    (v, rest)
}

#[test]
fn garage_matches_julia() {
    let Some(path) = oracle() else { eprintln!("no oracle; skipped"); return };
    let text = std::fs::read_to_string(path).unwrap();
    let p = GarageParams::shipped();
    let (mut n, mut bad, mut near, mut skipped, mut maxrel) = (0usize, 0usize, 0usize, 0usize, 0.0f64);
    let mut kinds = std::collections::BTreeMap::<String, (usize, usize)>::new();
    for l in text.lines() {
        let kind: String = if l.starts_with("{\"k\":\"") { l[6..].split('"').next().unwrap().to_string() }
            else if l.contains(".toml\"") && l.starts_with("{\"path\"") { "garage_file".into() } else { "setup".into() };
        let ours: String = match kind.as_str() {
            "params" => {
                let f1 = |n: &str, v: String| format!("[{},{}]", jss(n), v);
                let a = |n: &str, x: &[f64; 2]| f1(n, jf(x));
                let s = |n: &str, x: f64| f1(n, jb(x));
                format!("{{\"k\":\"params\",\"v\":{}}}", jl(vec![a("L", &p.l), a("MR", &p.mr), a("MRq", &p.mrq), a("MRk", &p.mrk), s("bar_shown", p.bar_shown),
                    a("rh_mix", &p.rh_mix), a("s0", &p.s0), a("R0", &p.r0), a("unsprung", &p.unsprung), a("kt", &p.kt), s("kt_p", p.kt_p), a("rp", &p.rp),
                    a("karb", &p.karb), a("arm_beta", &p.arm_beta), a("kbump", &p.kbump), a("bump_gap", &p.bump_gap), s("trackratio", p.trackratio),
                    s("track_f", p.track_f), a("scrub", &p.scrub), s("cam_patch", p.cam_patch), a("cam_ref", &p.cam_ref), s("cam_jack", p.cam_jack),
                    s("cam_jack2", p.cam_jack2), s("W0", p.w0), s("front0", p.front0), s("fuel_kgL", p.fuel_kgl), s("fuel_front", p.fuel_front),
                    a("cam_gain", &p.cam_gain), a("cam_roll", &p.cam_roll), s("toe_gain", p.toe_gain), s("rpm_r", p.rpm_r)]))
            }
            "julia_setup" => format!("{{\"k\":\"julia_setup\",\"v\":{}}}", jl(["default", "ww103", "none"].iter().map(|key| format!("[{},{}]", jss(key), knobsjson(&julia_setup(&Knobs::default(), key).unwrap()))).collect())),
            "arb" => {
                let dia = f64::from_bits(u64::from_str_radix(&l.split("\"dia\":\"").nth(1).unwrap()[..16], 16).unwrap());
                let arm_s = l.split("\"arm\":\"").nth(1).unwrap().split("\",\"v\"").next().unwrap();
                let r = match (arb_rate(&p, 0, dia, arm_s), arb_rate(&p, 1, dia, arm_s)) {
                    (Ok(a), Ok(b)) => format!("{},{}", jb(a), jb(b)),
                    _ => "\"err\"".into(),
                };
                format!("{{\"k\":\"arb\",\"dia\":{},\"arm\":{},\"v\":[{}]}}", jb(dia), jss(arm_s), r)
            }
            "round1" => {
                let x = f64::from_bits(u64::from_str_radix(&l.split("\"x\":\"").nth(1).unwrap()[..16], 16).unwrap());
                format!("{{\"k\":\"round1\",\"x\":{},\"s\":{},\"i\":{}}}", jb(x), jss(&racer_data::jfmt::f64_string(round_digits1(x))), jss(&(x.round_ties_even() as i64).to_string()))
            }
            "syn" => {
                let kj = l.split("\"K\":").nth(1).unwrap();
                let mut i = 0;
                let k = knobs_of(&parse_j(kj.as_bytes(), &mut i));
                let warp = f64::from_bits(u64::from_str_radix(&l.split("\"warp\":\"").nth(1).unwrap()[..16], 16).unwrap());
                let i_ = l.split("\"i\":").nth(1).unwrap().split(',').next().unwrap();
                let v = variant(None, &k, warp, &p);
                format!("{{\"k\":\"syn\",\"i\":{i_},\"K\":{},\"warp\":{},\"p\":{{{v}}},\"j\":{{{v}}},\"gs\":{}}}", knobsjson(&k), jb(warp), jf(&gear_speeds_kmh(&k, &p)))
            }
            "garage_file" => {
                let rel = l.split("\"path\":\"").nth(1).unwrap().split('"').next().unwrap();
                let r = (|| -> Result<String, String> {
                    let txt = std::fs::read_to_string(format!("{UROOT}/{rel}")).map_err(|e| e.to_string())?;
                    let (base, k) = read_garage_text(&txt, &Knobs::default())?;
                    let (b2, k2) = read_garage_text(&garage_text(&k, &base), &Knobs::default())?;
                    let rt = knobsjson(&k2) == knobsjson(&k) && b2 == base;
                    let cl = match read_garage_classic_text(&txt) {
                        None => "null".to_string(),
                        Some(c) => {
                            let f = |x: Option<Vec<f64>>| x.map(|v| jf(&v)).unwrap_or("null".into());
                            format!("{{\"arb\":{},\"rate\":{},\"bump\":{},\"rebound\":{},\"camber\":{},\"toe\":{},\"ride\":{},\"rubber\":{}}}", f(c.arb.map(|x| x.to_vec())),
                                f(c.rate.map(|x| x.to_vec())), f(c.bump.map(|x| x.to_vec())), f(c.rebound.map(|x| x.to_vec())), f(c.camber.map(|x| x.to_vec())),
                                f(c.toe.map(|x| x.to_vec())), f(c.ride.map(|x| x.to_vec())), f(c.rubber.map(|x| x.to_vec())))
                        }
                    };
                    let v = variant(None, &k, 0.0, &p);
                    Ok(format!("\"base\":{},\"K\":{},\"rt\":{rt},\"cl\":{cl},\"p\":{{{v}}},\"j\":{{{v}}}", jss(&base), knobsjson(&k)))
                })();
                format!("{{\"path\":{},{}}}", jss(rel), r.unwrap_or("\"err\":true".into()))
            }
            _ => {
                let rel = l.split("\"path\":\"").nth(1).unwrap().split('"').next().unwrap();
                let b = std::fs::read(format!("{DATA}/{rel}")).unwrap();
                let doc = st::parse_setup_text(&String::from_utf8_lossy(&b), "f").unwrap();
                let sp = st::setup_params_of(&doc).unwrap();
                match knobs_from_setup(&sp) {
                    Err(_) => format!("{{\"path\":{},\"kerr\":true}}", jss(rel)),
                    Ok(k) => {
                        let v = variant(Some(&sp), &k, 0.0, &p);
                        format!("{{\"path\":{},\"K\":{},\"p\":{{{v}}},\"j\":{{{v}}}}}", jss(rel), knobsjson(&k))
                    }
                }
            }
        };
        n += 1;
        let e = kinds.entry(kind.clone()).or_default();
        e.0 += 1;
        let cut = |s: &str| s.find(",\"j\":").map(|i| i).unwrap_or(s.len());
        let (lo, oo) = (&l[..cut(l)], &ours[..cut(&ours)]);
        if lo != oo {
            bad += 1;
            e.1 += 1;
            if bad <= 3 {
                let i = lo.chars().zip(oo.chars()).take_while(|(a, b)| a == b).count();
                eprintln!("{kind} MISMATCH at {i}\n ours  {}\n julia {}", clip(oo, i), clip(lo, i));
            }
            continue;
        }
        if cut(l) < l.len() {
            let (jt, ot) = (&l[cut(l)..], &ours[cut(&ours)..]);
            if oo.contains("\"ok\":false") || jt.contains("\"ok\":false") { skipped += 1; continue; }
            let strip_desc = |s: &str| s.find(",\"desc\"").map(|i| s[..i].to_string()).unwrap_or(s.to_string());
            let (jt, ot) = (strip_desc(jt), strip_desc(ot));
            let ((jv, jr), (ov, or_)) = (tokens(&jt), tokens(&ot));
            if jr != or_ || jv.len() != ov.len() { bad += 1; e.1 += 1; eprintln!("{kind} j-structure differs: {}", clip(&jt, 0)); continue; }
            let mut worst = 0.0f64;
            for (a, b) in jv.iter().zip(ov.iter()) {
                if a.is_nan() && b.is_nan() { continue; }
                worst = worst.max((a - b).abs() / a.abs().max(b.abs()).max(1.0));
            }
            maxrel = maxrel.max(worst);
            if worst > 1e-7 { bad += 1; e.1 += 1; eprintln!("{kind} `\\` variant differs by {worst:e}: {}", clip(&jt, 0)); } else { near += 1; }
        }
    }
    for (k, (c, b)) in &kinds { eprintln!("garage {k}: {c} lines, {b} mismatches"); }
    eprintln!("garage: compared {n} lines, {bad} mismatches; {near} `\\`-variants within tolerance (max relative gap {maxrel:e}), {skipped} not converged (skipped)");
    assert_eq!(bad, 0);
}
