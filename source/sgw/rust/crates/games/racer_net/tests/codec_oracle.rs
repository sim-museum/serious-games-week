// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use racer_net::*;

fn unhex(s: &str) -> Vec<u8> {
    if s == "-" {
        return Vec::new();
    }
    (0..s.len() / 2).map(|i| u8::from_str_radix(&s[2 * i..2 * i + 2], 16).unwrap()).collect()
}
fn utext(s: &str) -> String {
    String::from_utf8(unhex(s)).unwrap()
}
fn fbits(s: &str) -> f64 {
    f64::from_bits(u64::from_str_radix(s, 16).unwrap())
}

#[test]
fn matches_julia_oracle() {
    let text = std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/tests/data/codec_oracle.txt")).unwrap();
    let mut counts: std::collections::BTreeMap<String, usize> = Default::default();
    for line in text.lines() {
        let f: Vec<&str> = line.split('|').collect();
        *counts.entry(f[0].to_string()).or_default() += 1;
        match f[0] {
            "POSE" => {
                let (build, pw) = (f[1], f[2]);
                let id: u8 = f[3].parse().unwrap();
                let tick: u32 = f[4].parse().unwrap();
                let port: u16 = f[5].parse().unwrap();
                let v: Vec<f64> = f[6].split(',').map(fbits).collect();
                let car: u8 = f[7].parse().unwrap();
                let want = unhex(f[8]);
                let got = encode_pose(buildtag(build), passwordtag(pw), id, tick, port, v.clone().try_into().unwrap(), car);
                assert_eq!(got, want, "encode {line}");
                let w = decode_pose(&want).unwrap();
                assert_eq!((w.id, w.tick, w.port, w.car, w.build_tag, w.pw_tag), (id, tick, port, car, buildtag(build), passwordtag(pw)));
                for i in 0..6 {
                    assert_eq!(w.vals[i].to_bits(), (v[i] as f32).to_bits(), "decode value {i} of {line}");
                }
            }
            "POSEDEF" => {
                let got = encode_pose(buildtag(f[1]), 0, 3, 77, 48100, [1.5, 2.5, 3.5, 0.5, 0.0, 0.0], 0xff);
                assert_eq!(got, unhex(f[2]));
            }
            "REFUSE" => {
                let reason: u8 = f[2].parse().unwrap();
                let t = utext(f[3]);
                let want = unhex(f[4]);
                assert_eq!(encode_refusal(reason, &t), want, "{line}");
                let (r, back) = decode_refusal(&want).unwrap();
                assert_eq!(r, reason);
                assert_eq!(back.as_bytes(), &t.as_bytes()[..t.len().min(255)]);
            }
            "REFTEXT" if f[2].parse::<u8>().unwrap() == REF_VERSION => {
                let t = refusal_text(REF_VERSION, &utext(f[3]), f[1]);
                assert!(iq_common::release::is_mismatch(&t) && t.contains("All players need the same release"), "{line}: {t}");
            }
            "REFTEXT" => {
                let want = utext(f[4]);
                assert_eq!(refusal_text(f[2].parse().unwrap(), &utext(f[3]), f[1]), want, "{line}");
            }
            "STATUS" => {
                let mut l = NetLink::open(0, if f[6] == "1" { Some(("127.0.0.1", 48555)) } else { None }, &Config { build: f[1].into(), ..Config::default() }).unwrap();
                l.ishost = f[2] == "true";
                l.refused = utext(f[3]);
                l.rx = f[4].parse().unwrap();
                l.t0 = 100.0;
                let dt: f64 = f[5].parse().unwrap();
                assert_eq!(l.status_text(100.0 + dt), utext(f[7]), "{line}");
            }
            "TAG" => assert_eq!(passwordtag(&utext(f[1])), f[2].parse::<u32>().unwrap()),
            "CHASSIS" => assert_eq!(chassis_slot(f[1].parse().unwrap(), f[2].parse().unwrap()), f[3].parse::<i64>().unwrap(), "{line}"),
            "STALE" => assert_eq!(is_stale(fbits(f[1])), f[2] == "true"),
            "PRED" => {
                let p = RemotePose { tick: 5, x: 12.5, y: 1.25, z: -40.0, yaw: fbits(f[1]), v: fbits(f[2]), steer: 0.3, car: 2 };
                let q = predict(&p, fbits(f[3]));
                let want: Vec<f64> = f[4].split(',').map(fbits).collect();
                let got = [q.x, q.y, q.z, q.yaw, q.v, q.steer];
                for i in 0..6 {
                    assert_eq!(got[i].to_bits(), want[i].to_bits(), "{line}: value {i}: {} vs {}", got[i], want[i]);
                }
                assert_eq!((q.tick.to_string(), q.car.to_string()), (f[5].to_string(), f[6].to_string()));
            }
            other => panic!("unknown oracle line {other}"),
        }
    }
    eprintln!("oracle lines compared: {counts:?}");
    assert_eq!(counts.values().sum::<usize>(), 510);
}
