// SPDX-License-Identifier: MPL-2.0

use vu_gd::*;

#[derive(Clone, Copy, Debug, PartialEq)]
enum T {
    F(f64),
    V(Vec3),
    W(Vec2),
    I(i64),
}

fn le_bytes(h: &str) -> Vec<u8> {
    (0..h.len()).step_by(2).map(|k| u8::from_str_radix(&h[k..k + 2], 16).unwrap()).collect()
}
fn f32s(h: &str) -> Vec<f32> {
    le_bytes(h).chunks(4).map(|c| f32::from_le_bytes(c.try_into().unwrap())).collect()
}

fn tok(s: &str) -> T {
    let (k, h) = s.split_at(2);
    match k {
        "f:" => T::F(f64::from_le_bytes(le_bytes(h).try_into().unwrap())),
        "v:" => {
            let a = f32s(h);
            T::V(Vec3::f32(a[0], a[1], a[2]))
        }
        "w:" => {
            let a = f32s(h);
            T::W(Vec2::f32(a[0], a[1]))
        }
        "i:" => T::I(h.parse().unwrap()),
        _ => panic!("token {s}"),
    }
}

fn same(a: T, b: T) -> bool {
    match (a, b) {
        (T::F(x), T::F(y)) => x.to_bits() == y.to_bits() || (x.is_nan() && y.is_nan()),
        (T::V(x), T::V(y)) => x.bits() == y.bits(),
        (T::W(x), T::W(y)) => x.bits() == y.bits(),
        (T::I(x), T::I(y)) => x == y,
        _ => false,
    }
}

fn f(t: T) -> f64 {
    match t {
        T::F(x) => x,
        _ => panic!(),
    }
}
fn v(t: T) -> Vec3 {
    match t {
        T::V(x) => x,
        _ => panic!(),
    }
}
fn w(t: T) -> Vec2 {
    match t {
        T::W(x) => x,
        _ => panic!(),
    }
}
fn i(t: T) -> i64 {
    match t {
        T::I(x) => x,
        _ => panic!(),
    }
}

#[test]
fn matches_godot() {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/../../tools/godot/corpus/gd_math_corpus.txt");
    let text = std::fs::read_to_string(path).expect("corpus (run tools/godot/gd_math_corpus.gd)");
    let names_v3 = [
        "length", "length_squared", "normalized", "distance_to", "dot", "cross", "rotated(UP)", "rotated(axis)",
        "lerp", "limit_length", "signed_angle_to", "angle_to", "snapped", "move_toward", "direction_to", "v*s",
        "v/t", "s*v", "a+b", "a-b", "a*b", "distance_squared_to", "-a",
    ];
    let names_v2 = [
        "length", "normalized", "angle", "rotated", "dot", "cross", "distance_to", "angle_to", "limit_length",
        "lerp", "v*s", "a+b", "a-b", "from_angle",
    ];
    let names_sc = [
        "clampf", "maxf", "minf", "signf", "lerpf", "deg_to_rad", "rad_to_deg", "wrapf", "smoothstep",
        "move_toward", "snappedf", "fposmod", "posmod", "roundi", "sin", "cos", "atan2", "sqrt", "exp", "asin",
        "acos", "pow", "log", "int", "absf", "fmod", "round",
    ];
    let mut bad: std::collections::BTreeMap<String, (usize, String)> = Default::default();
    let mut checked = 0usize;
    for line in text.lines() {
        let (lhs, rhs) = line.split_once(" | ").unwrap();
        let mut it = lhs.split(' ');
        let op = it.next().unwrap();
        let ins: Vec<T> = it.map(tok).collect();
        let outs: Vec<T> = rhs.split(' ').map(tok).collect();
        let (mine, names): (Vec<T>, &[&str]) = match op {
            "rng" => {
                let mut r = GdRng::with_seed(i(ins[0]) as u64);
                let mut m = vec![];
                for _ in 0..400 {
                    m.push(T::F(r.randf()));
                    m.push(T::F(r.randf_range(0.93, 1.0)));
                    m.push(T::F(r.randf_range(-2.5, 3.7)));
                    m.push(T::F(r.randfn(0.0, 1.0)));
                    m.push(T::F(r.randfn(1.2, 0.3)));
                    m.push(T::I(r.randi_range(0, 6)));
                    m.push(T::I(r.randi_range(10, -3)));
                    m.push(T::I(r.randi()));
                }
                (m, &["randf", "randf_range", "randf_range2", "randfn", "randfn2", "randi_range", "randi_range2", "randi"])
            }
            "v3" => {
                let (a, b, s, t, ax) = (v(ins[0]), v(ins[1]), f(ins[2]), f(ins[3]), v(ins[4]));
                (
                    vec![
                        T::F(a.length()),
                        T::F(a.length_squared()),
                        T::V(a.normalized()),
                        T::F(a.distance_to(b)),
                        T::F(a.dot(b)),
                        T::V(a.cross(b)),
                        T::V(a.rotated(Vec3::UP, s)),
                        T::V(a.rotated(ax, t)),
                        T::V(a.lerp(b, t)),
                        T::V(a.limit_length(absf(s))),
                        T::F(a.signed_angle_to(b, Vec3::UP)),
                        T::F(a.angle_to(b)),
                        T::V(a.snapped(Vec3::new(0.5, 0.25, 0.1))),
                        T::V(a.move_toward(b, absf(s))),
                        T::V(a.direction_to(b)),
                        T::V(a * s),
                        T::V(a / (if t != 0.0 { t } else { 1.5 })),
                        T::V(s * a),
                        T::V(a + b),
                        T::V(a - b),
                        T::V(a * b),
                        T::F(a.distance_squared_to(b)),
                        T::V(-a),
                    ],
                    &names_v3,
                )
            }
            "v2" => {
                let (a, b, s, t) = (w(ins[0]), w(ins[1]), f(ins[2]), f(ins[3]));
                (
                    vec![
                        T::F(a.length()),
                        T::W(a.normalized()),
                        T::F(a.angle()),
                        T::W(a.rotated(s)),
                        T::F(a.dot(b)),
                        T::F(a.cross(b)),
                        T::F(a.distance_to(b)),
                        T::F(a.angle_to(b)),
                        T::W(a.limit_length(absf(t))),
                        T::W(a.lerp(b, t)),
                        T::W(a * s),
                        T::W(a + b),
                        T::W(a - b),
                        T::W(Vec2::from_angle(s)),
                    ],
                    &names_v2,
                )
            }
            "sc" => {
                let (a, b, c) = (f(ins[0]), f(ins[1]), f(ins[2]));
                (
                    vec![
                        T::F(clampf(a, minf(b, c), maxf(b, c))),
                        T::F(maxf(a, b)),
                        T::F(minf(a, b)),
                        T::F(signf(a)),
                        T::F(lerpf(a, b, c)),
                        T::F(deg_to_rad(a)),
                        T::F(rad_to_deg(a)),
                        T::F(wrapf(a, -PI, PI)),
                        T::F(smoothstep(b, c, a)),
                        T::F(move_toward(a, b, absf(c))),
                        T::F(snappedf(a, 0.25)),
                        T::F(fposmod(a, 3.0)),
                        T::I(posmod(int(a * 10.0), 7)),
                        T::I(roundi(a)),
                        T::F(a.sin()),
                        T::F(a.cos()),
                        T::F(a.atan2(b)),
                        T::F(absf(a).sqrt()),
                        T::F(clampf(a, -30.0, 30.0).exp()),
                        T::F(clampf(a, -1.0, 1.0).asin()),
                        T::F(clampf(b, -1.0, 1.0).acos()),
                        T::F(absf(a).powf(0.7)),
                        T::F((absf(a) + 1.0).ln()),
                        T::I(int(a)),
                        T::F(absf(a)),
                        T::F(fmod(a, 2.5)),
                        T::F(round(a)),
                    ],
                    &names_sc,
                )
            }
            _ => panic!("op {op}"),
        };
        assert_eq!(mine.len(), outs.len(), "{op}: output count");
        for (k, (m, g)) in mine.iter().zip(outs.iter()).enumerate() {
            checked += 1;
            if !same(*m, *g) {
                let name = format!("{op}.{}", names[k % names.len()]);
                let e = bad.entry(name).or_insert((0, String::new()));
                if e.0 == 0 {
                    e.1 = format!("inputs {ins:?}: rust {m:?} godot {g:?}");
                }
                e.0 += 1;
            }
        }
    }
    for (name, (n, first)) in &bad {
        eprintln!("MISMATCH {name}: {n} cases; first {first}");
    }
    eprintln!("{checked} values checked");
    assert!(bad.is_empty(), "{} ops differ from Godot", bad.len());
}
