// SPDX-License-Identifier: MPL-2.0

use vu_gd::*;
use vu_sim::disc_flight as df;
use vu_sim::throw_bundle as tb;
use vu_sim::throw_solver as ts;
use vu_sim::var::{Arr, Dict, Key, Var};
use vu_sim::{arr, dict};

const POOL_N: i64 = 12;
const SPECIAL_S: [f64; 10] = [0.0, 0.05, 0.12, 0.119999, 0.3, 0.4, 0.5, 0.9, 0.899999, 1.0];
const BUTTONS: [&str; 7] = ["backhand", "forehand", "hammer", "floater", "dump", "bogus", "backhand"];
const POSES: [&str; 4] = ["", "tight", "deny_high", "bogus"];
const FAM_SPECIAL: [f64; 8] = [0.125, 0.375, 0.005, 0.015, 2.675, 1.005, 0.994999, 0.5];
const KEYKINDS: [&str; 10] =
    ["backhand", "forehand", "hammer", "cloud", "blade", "scoober", "upside_down_backhand", "push", "lefty_forehand", "zzz"];

fn hex(b: &[u8]) -> String {
    b.iter().map(|x| format!("{x:02x}")).collect()
}

struct G {
    r: GdRng,
    toks: Vec<String>,
    pool: Vec<Arr>,
}

impl G {
    fn rf(&mut self, a: f64, b: f64) -> f64 {
        self.r.randf_range(a, b)
    }
    fn ri(&mut self, a: i64, b: i64) -> i64 {
        self.r.randi_range(a, b)
    }
    fn str_tok(&mut self, s: &str) {
        self.toks.push(format!("s:{}", hex(s.as_bytes())));
    }
    fn ser(&mut self, x: &Var) {
        match x {
            Var::Nil => self.toks.push("n".into()),
            Var::Bool(b) => self.toks.push(if *b { "b:1".into() } else { "b:0".into() }),
            Var::Int(i) => self.toks.push(format!("i:{i}")),
            Var::Float(f) => self.toks.push(format!("f:{}", hex(&f.to_le_bytes()))),
            Var::Str(s) => self.str_tok(s),
            Var::V3(v) => {
                let mut b = Vec::new();
                for c in [v.x, v.y, v.z] {
                    b.extend_from_slice(&c.to_le_bytes());
                }
                self.toks.push(format!("v:{}", hex(&b)));
            }
            Var::Arr(a) => {
                self.toks.push(format!("[{}", a.len()));
                for e in a.items() {
                    self.ser(&e);
                }
            }
            Var::Dict(d) => {
                self.toks.push(format!("{{{}", d.len()));
                for (k, v) in d.items() {
                    match k {
                        Key::S(s) => self.str_tok(&s),
                        Key::I(i) => self.toks.push(format!("i:{i}")),
                        other => panic!("key {other:?}"),
                    }
                    self.ser(&v);
                }
            }
            other => panic!("ser {other:?}"),
        }
    }
    fn ser_pv(&mut self, p: &[Vec3]) {
        self.toks.push(format!("pv{}", p.len()));
        for q in p {
            self.ser(&Var::V3(*q));
        }
    }
    fn s<T: Into<Var>>(&mut self, x: T) {
        let v = x.into();
        self.ser(&v);
    }

    fn make_pool(&mut self) {
        ts::set(|s| *s = ts::ST_DEFAULT);
        ts::for_thrower(None, false);
        df::set_rigid(true);
        let kinds = ["backhand", "forehand", "hammer", "high_backhand"];
        for _ in 0..POOL_N {
            let tp = Vec3::new(self.rf(-30.0, 30.0), 0.0, self.rf(-10.0, 10.0));
            let ang = self.rf(-PI, PI);
            let dist = self.rf(8.0, 35.0);
            let ki = self.ri(0, 3);
            let huck = self.ri(0, 1) == 1;
            let io = self.ri(0, 1) == 1;
            let target = tp + Vec3::new(ang.cos(), 0.0, ang.sin()) * dist;
            let rel = ts::solve(tp, target, kinds[ki as usize], huck, io);
            let a = Arr::new();
            for (t, q) in rel.borrow().path.iter() {
                a.push(arr![*t, *q]);
            }
            self.pool.push(a);
        }
    }

    fn gen_path(&mut self) -> Arr {
        let use_pool = self.ri(0, 1) == 0;
        let pidx = self.ri(0, POOL_N - 1);
        let dx = self.rf(-20.0, 20.0);
        let dz = self.rf(-10.0, 10.0);
        let p0 = Vec3::new(self.rf(-30.0, 30.0), self.rf(0.8, 2.0), self.rf(-15.0, 15.0));
        let spd = self.rf(8.0, 25.0);
        let ang = self.rf(-PI, PI);
        let el = self.rf(-0.1, 0.6);
        let path = Arr::new();
        if use_pool {
            for e in self.pool[pidx as usize].items() {
                let e = e.arr();
                path.push(arr![e.at(0).f(), e.at(1).v3() + Vec3::new(dx, 0.0, dz)]);
            }
            return path;
        }
        let vx = spd * el.cos() * ang.cos();
        let vy = spd * el.sin();
        let vz = spd * el.cos() * ang.sin();
        for i in 0..120 {
            let t = i as f64 / 30.0;
            let pos = Vec3::new(p0.x as f64 + vx * t, p0.y as f64 + vy * t - 4.9 * t * t, p0.z as f64 + vz * t);
            path.push(arr![t, pos]);
            if (pos.y as f64) < 0.0 {
                break;
            }
        }
        path
    }

    fn gen_scene(&mut self, path: &Arr) -> (Dict, Arr, f64, f64, f64, f64) {
        let w = self.rf(0.0, 0.8);
        let kfrac = self.rf(0.6, 1.0);
        let mut piv = Vec3::ZERO;
        let mut piv_t = 0.0;
        if path.len() > 0 {
            let i = clampi(int(path.len() as f64 * kfrac) - 1, 0, path.len() as i64 - 1);
            let pe = path.at(i).arr();
            piv_t = pe.at(0).f();
            piv = pe.at(1).v3();
        }
        let ang = self.rf(-PI, PI);
        let stop = self.rf(2.0, 12.0);
        let lagv = self.rf(0.0, 0.6);
        let has_lag = self.ri(0, 1) == 1;
        let has_who = self.ri(0, 1) == 1;
        let who = self.ri(0, 6);
        let use_acc = self.ri(0, 1) == 1;
        let pace = self.rf(3.0, 8.0);
        let v0 = self.rf(0.0, 6.0);
        let vmax = self.rf(6.0, 9.0);
        let acc = self.rf(2.0, 8.0);
        let back = self.rf(0.0, 4.0);
        let jx = self.rf(-2.0, 2.0);
        let jz = self.rf(-2.0, 2.0);
        let top = self.rf(2.0, 4.0);
        let reach = self.rf(0.5, 1.2);
        let dir = Vec3::new(ang.cos(), 0.0, ang.sin());
        let recv = dict! {"pos" => Vec3::ZERO, "dir" => dir, "stop" => stop, "top" => top, "reach" => reach};
        if has_lag {
            recv.set("lag", lagv);
        }
        if has_who {
            recv.set("who", who);
        }
        if use_acc {
            recv.set("v0", v0);
            recv.set("vmax", vmax);
            recv.set("acc", acc);
        } else {
            recv.set("pace", pace);
        }
        let run_p = minf(tb::recv_run_(&recv, maxf(w + piv_t - recv.get("lag", 0.0).f(), 0.0)), stop);
        recv.set("pos", Vec3::new(piv.x as f64, 0.0, piv.z as f64) - dir * (run_p + back - 2.0) + Vec3::new(jx, 0.0, jz));
        let defs = Arr::new();
        let nd = self.ri(0, 4);
        for _ in 0..nd {
            let ox = self.rf(-9.0, 9.0);
            let oz = self.rf(-9.0, 9.0);
            let vx = self.rf(-4.0, 4.0);
            let vz = self.rf(-4.0, 4.0);
            let speed = self.rf(2.0, 6.0);
            let tall = self.rf(1.5, 1.95);
            let mark = self.ri(0, 2) == 0;
            let has_leap = self.ri(0, 4) == 0;
            let leap = self.rf(0.0, 0.6);
            let pose_i = self.ri(0, 4);
            let has_of = self.ri(0, 2) == 0;
            let of = self.ri(0, 6);
            let has_vel = self.ri(0, 3) != 0;
            let d = dict! {"pos" => Vec3::new(piv.x as f64 + ox, 0.0, piv.z as f64 + oz), "speed" => speed, "tall" => tall, "mark" => mark};
            if has_vel || !mark {
                d.set("vel", Vec3::new(vx, 0.0, vz));
            }
            if has_leap {
                d.set("leap", leap);
            }
            if pose_i < 4 {
                d.set("pose", POSES[pose_i as usize]);
            }
            if has_of {
                d.set("of", of);
            }
            defs.push(d);
        }
        let react = self.rf(0.1, 0.5);
        let rw = self.rf(0.0, 0.9);
        let use_rw = self.ri(0, 1) == 1;
        let mk = self.rf(0.0, 1.5);
        let use_mk = self.ri(0, 2) == 0;
        (recv, defs, w, react, if use_rw { rw } else { -1.0 }, if use_mk { mk } else { 1.0 })
    }

    fn ids(&self) -> Vec<String> {
        tb::rows().items().iter().map(|r| r.dict().at("id").s().to_string()).collect()
    }

    fn rand_rows(&mut self, maxn: i64, maxc: i64) -> Dict {
        let id_list = self.ids();
        let rows = dict! {};
        let nrows = self.ri(0, maxn);
        for _ in 0..nrows {
            let c = self.ri(0, maxc);
            let i = self.ri(0, id_list.len() as i64 - 1);
            rows.set(id_list[i as usize].as_str(), c);
        }
        rows
    }

    fn pick_variants(&mut self, weighed: &Arr, rows: &Dict) {
        let nh = self.ri(0, 8);
        let history = Arr::new();
        for _ in 0..nh {
            let i = self.ri(0, tb::AI_FAMILIES.len() as i64 - 1);
            let f = tb::AI_FAMILIES[i as usize];
            history.push(tb::family_key(&arr![f.0, f.1]));
        }
        history.push("zz@0.00");
        let variants: [(bool, &str, Dict); 7] = [
            (true, "", dict! {}),
            (false, "", dict! {}),
            (true, "match", rows.clone()),
            (false, "match", rows.clone()),
            (true, "show", rows.clone()),
            (true, "show", dict! {}),
            (true, "match", dict! {}),
        ];
        for edge in [true, false] {
            tb::set_overhead_edge_on(edge);
            for v in &variants {
                self.s(tb::pick(weighed, &history, v.0, v.1, &v.2));
            }
            self.s(tb::mix_cost_(weighed, rows));
            self.s(tb::pick_show_(weighed, &history, rows));
        }
        tb::set_overhead_edge_on(true);
    }

    fn do_case(&mut self, k: i64) -> String {
        self.toks = Vec::new();
        let m = k % 10;
        self.toks.push(format!("m{m}"));
        let id_list = self.ids();
        if m == 0 {
            let s = self.rf(-0.3, 1.4);
            for id in &id_list {
                let row = tb::row(id);
                self.s(row.clone());
                self.s(tb::is_band(&row));
                self.s(tb::slices(&row));
                self.s(tb::slice_of(&row, s));
                self.s(tb::slice_of(&row, 0.25));
                self.s(tb::slice_of(&row, 1.0));
                let sm = tb::samples(&row);
                self.s(Arr::from_vec(sm.iter().map(|&x| Var::Float(x)).collect()));
                self.s(tb::made_with(&row, "pad"));
                self.s(tb::made_with(&row, "keys"));
                let t = tb::triggers(&row, s);
                self.s(arr![t[0], t[1]]);
            }
            self.s(tb::row(""));
            self.s(tb::row("nope"));
            self.s(tb::rows().len() as i64);
        } else if m == 1 {
            for id in &id_list {
                let row = tb::row(id);
                let idx = self.ri(0, 10);
                let v = self.rf(0.0, 1.0);
                let s1 = if idx < 10 { SPECIAL_S[idx as usize] } else { v };
                let side = ["backhand", "forehand"][self.ri(0, 1) as usize];
                let dist = self.rf(3.0, 30.0);
                let s2 = self.rf(0.0, 1.0);
                self.s(tb::opts_for(&row, s1, side, dist));
                self.s(tb::opts_for(&row, s2, side, dist));
                self.s(tb::opts_for(&row, s1, "backhand", 10.0));
                self.s(tb::opts_for(&row, 1.0, side, dist));
            }
        } else if m == 2 {
            for _ in 0..60 {
                let bt = BUTTONS[self.ri(0, 6) as usize];
                let lb = self.ri(0, 1) == 1;
                let rb = self.ri(0, 1) == 1;
                let x = self.ri(0, 1) == 1;
                let y = self.ri(0, 1) == 1;
                let li = self.ri(0, 4);
                let lrand = self.rf(0.0, 1.0);
                let ti = self.ri(0, 4);
                let trand = self.rf(0.0, 1.0);
                let lt = [0.0, 0.05, 0.12, lrand, 1.0][li as usize];
                let rt = [0.0, 0.05, 0.12, trand, 1.0][ti as usize];
                let u = self.ri(0, 1) == 1;
                tb::set_udbh_on(u);
                self.s(tb::classify(bt, lb, rb, x, y, lt, rt));
            }
            tb::set_udbh_on(false);
        } else if m == 3 {
            for kind in KEYKINDS {
                for hs in [(false, false), (true, false), (false, true), (true, true)] {
                    self.s(tb::classify_keys(kind, hs.0, hs.1));
                }
            }
            for _ in 0..12 {
                let i = self.ri(0, id_list.len() as i64 - 1);
                let idx = self.ri(0, 8);
                let v = self.rf(0.0, 1.0);
                let fv = if idx < 8 { FAM_SPECIAL[idx as usize] } else { v };
                let key = tb::family_key(&arr![id_list[i as usize].as_str(), fv]);
                self.str_tok(&key);
            }
            for f in tb::AI_FAMILIES {
                let key = tb::family_key(&arr![f.0, f.1]);
                self.str_tok(&key);
            }
            for id in &id_list {
                self.s(tb::mix_group(id));
            }
            for id in ["zzz", "", "hammer_x", "k_high_bh", "k_io_bh", "k_io_fh", "fhx", "udbh2"] {
                self.s(tb::mix_group(id));
            }
        } else if m == 4 {
            for _ in 0..6 {
                let path = self.gen_path();
                let mut pts: Vec<Vec3> = Vec::new();
                let dup = self.ri(0, 3) == 0;
                let cut = self.ri(0, 4);
                for e in path.items() {
                    let q = e.arr().at(1).v3();
                    pts.push(q);
                    if dup {
                        pts.push(q);
                    }
                }
                if cut == 0 {
                    pts = Vec::new();
                } else if cut == 1 && !pts.is_empty() {
                    pts.truncate(1);
                } else if cut == 2 && pts.len() > 1 {
                    pts.truncate(2);
                }
                let n = self.ri(2, 12);
                let res = tb::resample(&pts, n);
                self.ser_pv(&res);
            }
            for _ in 0..20 {
                let a = Vec3::new(self.rf(-10.0, 10.0), self.rf(0.0, 2.0), self.rf(-10.0, 10.0));
                let same = self.ri(0, 9) == 0;
                let mut b = a + Vec3::new(self.rf(-6.0, 6.0), self.rf(-1.0, 1.0), self.rf(-6.0, 6.0));
                if same {
                    b = a;
                }
                let onl = self.ri(0, 4) == 0;
                let u = self.rf(0.1, 0.9);
                let cn = Vec3::new(self.rf(-0.6, 0.6), self.rf(0.0, 1.5), self.rf(-0.6, 0.6));
                let cfar = Vec3::new(self.rf(-10.0, 10.0), self.rf(0.0, 1.5), self.rf(-10.0, 10.0));
                let mut c = a.lerp(b, u) + cn;
                if onl {
                    c = a + (b - a) * u;
                }
                let far = self.ri(0, 4) == 0;
                if far {
                    c = cfar;
                }
                let rr = self.rf(0.1, 1.0);
                let use_r = self.ri(0, 1) == 1;
                self.s(if use_r { tb::round_body(a, b, c, rr) } else { tb::round_body(a, b, c, tb::SHIELD_R) });
            }
            for _ in 0..20 {
                let h = self.rf(-0.1, 3.2);
                let tall = self.rf(1.4, 2.0);
                self.s(tb::block_reach_(h, tall));
                let (a, d, band) = tb::block_reach(h, tall);
                let arr_ = tb::block_reach_(h, tall);
                assert!(a == arr_.at(0).f() && d == arr_.at(1).f() && band == if arr_.len() > 2 { arr_.at(2).i() } else { 0 });
            }
            for _ in 0..20 {
                let h = self.rf(0.0, 3.0);
                let top = self.rf(1.5, 3.0);
                let reach = self.rf(0.3, 1.2);
                self.s(tb::catch_reach(h, top, reach));
            }
            for _ in 0..30 {
                let a = self.rf(-PI, PI);
                let sp = self.rf(0.0, 8.0);
                let rc = Vec3::new(self.rf(-10.0, 10.0), 0.0, self.rf(-10.0, 10.0));
                let dirv = Vec3::new(a.cos(), 0.0, a.sin());
                let back = self.rf(0.0, 3.0);
                let j1 = self.rf(-1.0, 1.0);
                let j2 = self.rf(-1.0, 1.0);
                let ahead = self.rf(-1.0, 4.0);
                let j3 = self.rf(-1.0, 1.0);
                let j4 = self.rf(-1.0, 1.0);
                let c = rc - dirv * back + Vec3::new(j1, 0.0, j2);
                let q = rc + dirv * ahead + Vec3::new(j3, self.rf(0.5, 2.0), j4);
                self.s(tb::trailing(c, rc, dirv * sp, q));
            }
            for _ in 0..10 {
                let mut recv = dict! {"pace" => self.rf(3.0, 8.0)};
                let accv = self.ri(0, 1) == 1;
                let v0 = self.rf(0.0, 6.0);
                let vmax = self.rf(0.0, 9.0);
                let acc = self.rf(2.0, 8.0);
                let t = self.rf(-0.2, 4.0);
                if accv {
                    recv = dict! {"pace" => 5.0, "v0" => v0, "vmax" => vmax, "acc" => acc};
                }
                self.s(tb::recv_run_(&recv, t));
                self.s(tb::recv_speed_(&recv, t));
            }
        } else if m <= 7 {
            let (mut ok_n, mut caught) = (0, 0);
            for _ in 0..4 {
                for i in 0..6 {
                    let path = self.gen_path();
                    let (recv, defs, w, react, rw, mk) = self.gen_scene(&path);
                    let res = match i % 3 {
                        0 => tb::weigh(&path, w, &defs, &recv, react, -1.0, 1.0),
                        1 => tb::weigh(&path, w, &defs, &recv, react, rw, mk),
                        _ => tb::weigh(&path, w, &defs, &recv, react, rw, 1.0),
                    };
                    self.s(res.clone());
                    if res.at("ok").truthy() {
                        ok_n += 1;
                    }
                    if res.at("catch").f() >= 0.0 {
                        caught += 1;
                    }
                }
            }
            STATS.with(|s| {
                s.set((s.get().0 + ok_n, s.get().1 + caught));
            });
        } else if m == 8 {
            let weighed = Arr::new();
            for f in tb::AI_FAMILIES {
                let path = self.gen_path();
                let (recv, defs, w, react, rw, mk) = self.gen_scene(&path);
                let res = tb::weigh(&path, w, &defs, &recv, react, rw, mk);
                weighed.push(arr![arr![f.0, f.1], res]);
            }
            let rows = self.rand_rows(6, 8);
            self.pick_variants(&weighed, &rows);
        } else {
            let weighed = Arr::new();
            for f in tb::AI_FAMILIES {
                let okv = self.ri(0, 3) != 0;
                let sc = self.ri(-8, 8) as f64 * 0.25;
                let res = dict! {"ok" => okv, "why" => "", "catch" => 1.0, "near_d" => 0.0, "near_r" => 0.5, "score" => if okv { sc } else { -1e9 }};
                weighed.push(arr![arr![f.0, f.1], res]);
            }
            let rows = self.rand_rows(8, 6);
            self.pick_variants(&weighed, &rows);
            self.s(tb::row("floater"));
        }
        format!("case {k} {}", self.toks.join(" "))
    }
}

thread_local! {
    static STATS: std::cell::Cell<(i64, i64)> = const { std::cell::Cell::new((0, 0)) };
}

#[test]
fn throw_bundle_matches_godot() {
    let text = std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/../../tools/godot/corpus/bundle_corpus.txt")).unwrap();
    let mut g = G { r: GdRng::with_seed(4242), toks: Vec::new(), pool: Vec::new() };
    g.make_pool();
    let (mut values, mut bad) = (0usize, 0usize);
    for (k, line) in text.lines().enumerate() {
        let mine = g.do_case(k as i64);
        values += line.split(' ').count();
        if mine != line {
            let (a, b): (Vec<&str>, Vec<&str>) = (mine.split(' ').collect(), line.split(' ').collect());
            let i = (0..a.len().min(b.len())).find(|&i| a[i] != b[i]).unwrap_or(a.len().min(b.len()));
            if bad == 0 {
                eprintln!("first mismatch: case {k} (m{}) token {i}: rust {:?} godot {:?} (counts {} vs {})", k % 10, a.get(i), b.get(i), a.len(), b.len());
            }
            bad += 1;
        }
    }
    ts::set(|s| *s = ts::ST_DEFAULT);
    df::set_rigid(true);
    let st = STATS.with(|s| s.get());
    eprintln!("{values} values checked ({} cases; weigh: {} ok, {} caught of 2160)", text.lines().count(), st.0, st.1);
    assert_eq!(bad, 0, "{bad} cases differ");
}
