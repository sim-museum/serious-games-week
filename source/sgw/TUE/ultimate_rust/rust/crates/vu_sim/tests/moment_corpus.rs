#![cfg(feature = "match")]
// SPDX-License-Identifier: MPL-2.0

use std::io::Write;
use vu_gd::*;
use vu_sim::match_::{Match, DT};
use vu_sim::moment;
use vu_sim::var::{Dict, Key, Var};

const WINDS: [(f64, f64, f64); 4] = [(7.0, 0.0, 1.0), (-2.0, 0.0, 2.5), (-5.0, 0.0, 0.5), (0.4, 0.0, 3.4)];

fn hex(b: &[u8]) -> String {
    b.iter().map(|x| format!("{x:02x}")).collect()
}

fn ser_key(k: &Key) -> String {
    match k {
        Key::S(s) => format!("s{}:{}", s.chars().count(), s),
        Key::I(i) => format!("i{i}"),
        other => panic!("key {other:?}"),
    }
}

fn ser(v: &Var) -> String {
    match v {
        Var::Int(i) => format!("i{i}"),
        Var::Float(f) => format!("f{}", hex(&f.to_le_bytes())),
        Var::Bool(b) => if *b { "b1".into() } else { "b0".into() },
        Var::Str(s) => format!("s{}:{}", s.chars().count(), s),
        Var::V2(p) => format!("v2{}", hex(&[p.x.to_le_bytes(), p.y.to_le_bytes()].concat())),
        Var::V3(p) => format!("v3{}", hex(&[p.x.to_le_bytes(), p.y.to_le_bytes(), p.z.to_le_bytes()].concat())),
        Var::Arr(a) => format!("[{}]", a.items().iter().map(ser).collect::<Vec<_>>().join(",")),
        Var::Dict(d) => format!(
            "{{{}}}",
            d.items().iter().map(|(k, v)| format!("{}={}", ser_key(k), ser(v))).collect::<Vec<_>>().join(",")
        ),
        Var::Nil => "nil".into(),
        other => panic!("ser {other:?}"),
    }
}

fn fnv(s: &str) -> u64 {
    let mut h: u64 = 0xcbf29ce484222325;
    for b in s.bytes() {
        h = (h ^ b as u64).wrapping_mul(0x100000001b3);
    }
    h
}

fn gd_hex(h: u64) -> String {
    let x = h as i64;
    if x < 0 { format!("-{:015x}", -(x as i128)) } else { format!("{:016x}", x) }
}

fn size(info: &Dict, k: &str) -> usize {
    info.at(k).arr().len()
}

#[test]
fn moment_matches_godot() {
    let text = std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/../../tools/godot/corpus/moment_corpus.txt")).unwrap();
    let mut lines = text.lines();
    let full_out = if std::env::var("MOMENT_FULL").is_ok() {
        Some(std::fs::File::create(std::env::var("MOMENT_FULL_OUT").unwrap()).unwrap())
    } else {
        None
    };
    let mut full_out = full_out;
    let runs: [(&str, i64); 9] = [
        ("match", 1), ("match", 2), ("match", 3), ("match", 4), ("match", 5), ("match", 6), ("pickup", 1), ("pickup", 2),
        ("pickup_small", 1),
    ];
    let mut n = 0;
    for (mode, seed) in runs {
        let mut m = Match::new(seed, -1);
        m.async_ai = false;
        match mode {
            "pickup" => m.start_pickup(false),
            "pickup_small" => m.start_pickup(true),
            _ => {}
        }
        let mut k = 0;
        for tick in 0..6000 {
            m.step(DT);
            if tick % 100 != 99 {
                continue;
            }
            k += 1;
            for team in 0..2i64 {
                let d = (1 - m.offence) as usize;
                let o = m.offence as usize;
                let saved = (m.wind, m.stall_called, m.defence[d].clone(), m.play[o].clone());
                if k % 5 != 0 {
                    let w = WINDS[k % 5 - 1];
                    m.wind = Vec3::new(w.0, w.1, w.2);
                }
                if k % 7 == 3 {
                    m.stall_called = 7;
                }
                if k % 3 == 2 {
                    m.defence[d] = "zone".into();
                }
                if k % 4 == 1 {
                    m.play[o] = "horizontal".into();
                }
                let info = moment::read(&mut m, team);
                let s = ser(&Var::Dict(info.clone()));
                let sizes = format!(
                    "{} {} {} {} {} {}",
                    size(&info, "players"), size(&info, "options"), size(&info, "moves"), size(&info, "ideas"),
                    size(&info, "drills"), size(&info, "blind")
                );
                let head = format!("{mode} {seed} {tick} {team} {sizes}");
                if let Some(f) = full_out.as_mut() {
                    writeln!(f, "{head} {s}").unwrap();
                }
                let want = lines.next().unwrap();
                if full_out.is_none() {
                    assert_eq!(want, format!("{head} {}", gd_hex(fnv(&s))), "read {n}");
                }
                n += 1;
                m.wind = saved.0;
                m.stall_called = saved.1;
                m.defence[d] = saved.2;
                m.play[o] = saved.3;
            }
        }
    }
    let table: Vec<Var> = moment::TEAM_LINES.iter().map(|(a, b)| Var::Arr(vu_sim::arr![*a, *b])).collect();
    assert_eq!(lines.next().unwrap(), format!("table {}", ser(&Var::Arr(vu_sim::var::Arr::from_vec(table)))));
    assert!(n >= 1000, "{n} reads");
}
