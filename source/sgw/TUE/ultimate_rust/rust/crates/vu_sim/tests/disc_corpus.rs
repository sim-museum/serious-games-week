// SPDX-License-Identifier: MPL-2.0

use vu_gd::*;
use vu_sim::disc_flight::{self as df, State};

fn le(h: &str) -> Vec<u8> {
    (0..h.len()).step_by(2).map(|k| u8::from_str_radix(&h[k..k + 2], 16).unwrap()).collect()
}
fn tv(t: &str) -> Vec3 {
    let b = le(&t[2..]);
    let g = |i: usize| f32::from_le_bytes(b[i * 4..i * 4 + 4].try_into().unwrap());
    Vec3::f32(g(0), g(1), g(2))
}
fn tf(t: &str) -> f64 {
    f64::from_le_bytes(le(&t[2..]).try_into().unwrap())
}

#[test]
fn paths_match_godot() {
    let text = std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/../../tools/godot/corpus/disc_corpus.txt")).unwrap();
    let mut r = GdRng::with_seed(4242);
    let (mut points, mut bad) = (0usize, 0usize);
    for (k, line) in text.lines().enumerate() {
        let (lhs, rhs) = line.split_once(" | ").unwrap();
        let ins: Vec<&str> = lhs.split(' ').collect();
        let model = k % 4;
        let heading = Vec3::new(r.randf_range(-1.0, 1.0), 0.0, r.randf_range(-1.0, 1.0)).normalized();
        let p = r.randf_range(-0.3, 0.4);
        let ro = r.randf_range(-0.8, 0.8);
        let n = df::attitude(heading, p, ro);
        let speed = r.randf_range(4.0, 28.0);
        let vel = heading.rotated(heading.cross(Vec3::UP).normalized(), r.randf_range(-0.2, 0.5)) * speed;
        let pos = Vec3::new(r.randf_range(-40.0, 40.0), r.randf_range(0.6, 1.8), r.randf_range(-15.0, 15.0));
        let mut s = State::new(pos, vel, n);
        s.set_spin(r.randf_range(-90.0, 90.0));
        let mut wind = Vec3::ZERO;
        if model == 2 {
            s.power = true;
            s.p_roll0 = r.randf_range(-1.0, 1.0);
            s.p_twist = r.randf_range(-0.8, 0.8);
            s.p_alpha = r.randf_range(0.0, 0.15);
        }
        if model == 3 {
            wind = Vec3::new(r.randf_range(-6.0, 6.0), 0.0, r.randf_range(-6.0, 6.0));
        }
        assert_eq!(heading.bits(), tv(ins[2]).bits(), "release {k}: heading");
        assert_eq!(n.bits(), tv(ins[3]).bits(), "release {k}: attitude");
        assert_eq!(s.pos.bits(), tv(ins[4]).bits(), "release {k}: pos");
        assert_eq!(s.vel.bits(), tv(ins[5]).bits(), "release {k}: vel");
        assert_eq!(s.ang.bits(), tv(ins[6]).bits(), "release {k}: spin");
        assert_eq!(wind.bits(), tv(ins[7]).bits(), "release {k}: wind");
        df::set_rigid(model != 1);
        let catch_h = if k % 3 == 0 { 0.0 } else { 1.2 };
        let path = if model == 3 && k % 8 == 3 {
            let d = r.randf_range(5.0, 60.0);
            df::simulate_to(&s, df::DT, s.pos, heading, d, 12.0, wind)
        } else {
            df::simulate(&s, df::DT, catch_h, 12.0, wind)
        };
        let toks: Vec<&str> = rhs.split(' ').collect();
        assert_eq!(path.len() * 2, toks.len(), "release {k} (model {model}): path length");
        for (j, (t, q)) in path.iter().enumerate() {
            points += 1;
            if t.to_bits() != tf(toks[2 * j]).to_bits() || q.bits() != tv(toks[2 * j + 1]).bits() {
                if bad == 0 {
                    eprintln!("first mismatch: release {k} model {model} point {j}: rust {t} {q:?} godot {} {:?}", tf(toks[2 * j]), tv(toks[2 * j + 1]));
                }
                bad += 1;
                break;
            }
        }
    }
    df::set_rigid(true);
    eprintln!("{points} path points checked");
    assert_eq!(bad, 0, "{bad} paths differ");
}
