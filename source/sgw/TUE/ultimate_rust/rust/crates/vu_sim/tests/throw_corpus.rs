// SPDX-License-Identifier: MPL-2.0

use vu_gd::*;
use vu_sim::disc_flight as df;
use vu_sim::player_state::PlayerState;
use vu_sim::release::Release;
use vu_sim::throw_solver as ts;
use vu_sim::var::Shared;

const KS: [&str; 15] = [
    "backhand", "forehand", "hammer", "pull", "pull_forehand", "high_backhand", "high_forehand", "cloud", "blade", "scoober",
    "upside_down_backhand", "push", "lefty_forehand", "low_backhand", "low_forehand",
];

fn hex(b: &[u8]) -> String {
    b.iter().map(|x| format!("{x:02x}")).collect()
}

#[derive(Default)]
struct T(Vec<String>);
impl T {
    fn f(&mut self, x: f64) {
        self.0.push(format!("f:{}", hex(&x.to_le_bytes())));
    }
    fn v(&mut self, x: Vec3) {
        let mut b = Vec::new();
        for c in [x.x, x.y, x.z] {
            b.extend_from_slice(&c.to_le_bytes());
        }
        self.0.push(format!("v:{}", hex(&b)));
    }
    fn b(&mut self, x: bool) {
        self.0.push(if x { "b:1".into() } else { "b:0".into() });
    }
    fn n(&mut self, x: i64) {
        self.0.push(format!("i:{x}"));
    }
    fn arr4(&mut self, a: Option<[f64; 4]>) {
        match a {
            None => self.n(-1),
            Some(a) => {
                self.n(a.len() as i64);
                for e in a {
                    self.f(e);
                }
            }
        }
    }
    fn path(&mut self, p: &ts::Path) {
        self.n(p.len() as i64);
        for (t, q) in p {
            self.f(*t);
            self.v(*q);
        }
    }
    fn state(&mut self, s: &df::State) {
        self.v(s.pos);
        self.v(s.vel);
        self.v(s.normal);
        self.v(s.ang);
        self.f(s.time);
        self.b(s.power);
        self.f(s.p_roll0);
        self.f(s.p_twist);
        self.f(s.p_alpha);
        self.b(s.p_topped);
    }
    fn rel(&mut self, x: &Shared<Release>) {
        let x = x.borrow();
        self.f(x.speed);
        self.v(x.arrival);
        self.f(x.flight_time);
        self.b(x.reachable);
        self.b(x.inside_out);
        self.b(x.touch);
        self.b(x.outside_in);
        self.f(x.bounce);
        self.f(x.floaty);
        self.f(x.high);
        self.b(x.huck);
        self.b(x.power);
        self.state(&x.state.as_ref().unwrap().borrow());
        self.path(&x.path);
    }
}

fn opt(r: &mut GdRng) -> f64 {
    let u = r.randf();
    if r.randi_range(0, 2) == 0 { u } else { 0.0 }
}

fn do_case(r: &mut GdRng, k: i64) -> String {
    ts::set(|s| *s = ts::ST_DEFAULT);
    ts::for_thrower(None, false);
    df::set_rigid(true);
    let mut t = T::default();
    let m = k % 12;
    let ti = r.randi_range(0, 4);
    let hgt = r.randf_range(1.5, 1.95);
    let tk = r.randf_range(0.9, 1.2);
    let lefty = r.randi_range(0, 1) == 1;
    let whole = r.randi_range(0, 3) == 0;
    let wx = r.randf_range(-5.0, 5.0);
    let wz = r.randf_range(-5.0, 5.0);
    let wmode = r.randi_range(0, 3);
    let low_aim = r.randi_range(0, 5) == 0;
    let point_mass = r.randi_range(0, 7) == 0;
    let fast = r.randi_range(0, 1) == 1;
    let tp = Vec3::new(r.randf_range(-40.0, 40.0), 0.0, r.randf_range(-15.0, 15.0));
    let ang = r.randf_range(-PI, PI);
    let mut dist = r.randf_range(3.0, 58.0);
    let ki = r.randi_range(0, 14);
    let huck = r.randi_range(0, 1) == 1;
    let io = r.randi_range(0, 2) == 0;
    let oi = r.randi_range(0, 1) == 1;
    let bounce = opt(r);
    let floaty = opt(r);
    let high = opt(r);
    let more = opt(r);
    let hook = opt(r);
    let more_p = r.randf();
    let dialed = r.randi_range(0, 2) != 0;
    let anhyz = if r.randi_range(0, 2) == 0 { r.randf_range(0.0, 45.0) } else { 0.0 };
    let bend = r.randi_range(0, 3) == 0;
    let pull_oi = r.randi_range(0, 2) == 0;
    let roll = r.randi_range(0, 3) == 0;
    let lift = r.randf_range(-4.0, 4.0);
    let cloud_high = r.randi_range(0, 2) == 0;
    let arc = if r.randi_range(0, 1) == 1 { r.randf() } else { 0.0 };
    let roll_over = r.randf();
    let spd = r.randf_range(8.0, 27.0);
    let force_roll = r.randf_range(-10.0, 10.0);
    let set_shape = r.randi_range(0, 1) == 1;
    let kind = KS[ki as usize];
    let bf = if ki % 2 == 0 { "backhand" } else { "forehand" };
    let pf = if ki % 2 == 0 { "pull" } else { "pull_forehand" };
    if ti == 0 {
        ts::for_thrower(None, whole);
    } else {
        let mut p = PlayerState::new(0, 0, 1);
        p.height = hgt;
        p.throw_k = tk;
        p.lefty = lefty;
        ts::for_thrower(Some(&p), whole);
    }
    if wmode == 1 {
        ts::set(|s| {
            s.wind = Vec3::new(wx, 0.0, wz);
            s.wind_tilt = s.wind;
        });
    } else if wmode == 2 {
        ts::set(|s| s.wind_tilt = Vec3::new(wx, 0.0, wz));
    }
    if low_aim {
        ts::set(|s| s.aim_height = 0.9);
    }
    df::set_rigid(!point_mass);
    if fast {
        ts::set(|s| {
            s.rounds = 2;
            s.iters = 8;
        });
    }
    ts::set(|s| {
        s.cloud_high = cloud_high;
        s.arc = arc;
        s.roll_over = roll_over;
    });
    if m != 4 && m != 7 && m != 0 {
        dist = minf(dist, 36.0);
    }
    let target = tp + Vec3::new(ang.cos(), 0.0, ang.sin()) * dist;
    let heading = Vec3::new(ang.cos(), 0.0, ang.sin());
    t.0.push(format!("m{m}"));
    t.v(tp);
    t.v(target);
    match m {
        0 => t.rel(&ts::solve(tp, target, kind, huck, io)),
        1 => t.rel(&ts::solve_auto(tp, target, kind, io)),
        2 => t.rel(&ts::solve_touch(tp, target, bf)),
        3 => t.rel(&ts::solve_shaped(tp, target, kind, io, oi, bounce, floaty, high, more, hook)),
        4 => t.rel(&ts::solve_power(tp, target, bf, more_p, dialed, anhyz, bend)),
        5 => t.rel(&ts::solve_pull(tp, target, pf, pull_oi, more_p, roll, lift)),
        6 => t.rel(&ts::solve_hammer(tp, target, io, oi, more)),
        7 => t.rel(&ts::solve_flat_long(tp, target, bf)),
        8 | 9 => {
            if set_shape {
                ts::set(|s| s.shape = ts::Shape { set: true, oi, io, bounce, floaty, high, more, hook });
            }
            ts::set(|s| {
                s.force_roll = force_roll;
                s.touch = k % 3 == 0;
            });
            let kinds = [kind, KS[((ki + 7) % 15) as usize], bf, "cloud", "hammer"];
            for kk in kinds {
                t.state(&ts::release_state(tp, heading, kk, huck, io, spd, dist));
                t.state(&ts::release_state(tp, heading, kk, !huck, !io, spd, -1.0));
                t.v(ts::release_point(tp, heading, kk, dist));
                t.v(ts::release_point(tp, heading, kk, -1.0));
                t.f(ts::release_forward(kk, dist));
                t.arr4(ts::profile(kk, io, dist));
                t.arr4(ts::profile(kk, !io, 10.0));
            }
            t.v(ts::overhand_point(tp, heading, dist));
            t.v(ts::overhand_point(tp, heading, -1.0));
            t.f(ts::cloud_range(cloud_high));
            t.f(ts::cloud_range(!cloud_high));
            t.f(ts::force_roll_for(dist));
            t.f(ts::power_nose(dist));
            t.f(ts::power_twist(spd));
            t.f(ts::power_hyzer(spd, more_p));
            t.f(ts::power_reach());
            t.b(ts::shaped_());
            t.b(ts::bent_());
            t.b(ts::bouncing_());
            t.v(ts::across_(kind, heading, target - tp));
            t.b(ts::is_power(tp, target, bf, io));
            t.arr4(Some(ts::interp(&ts::PROFILE_CLOUD, dist)));
        }
        10 => t.rel(&ts::solve(tp, target, pf, huck, io)),
        11 => t.rel(&ts::solve_shaped(tp, target, bf, io, oi, bounce, floaty, high, more, hook)),
        _ => unreachable!(),
    }
    if m == 9 {
        let st = ts::release_state(tp, heading, bf, huck, false, spd, dist);
        let wind = ts::st().wind;
        let p1 = df::simulate(&st, ts::SOLVE_DT, ts::st().aim_height, 12.0, wind);
        let p2 = df::simulate_to(&st, ts::SOLVE_DT, tp, heading, dist, 12.0, wind);
        let p3 = df::simulate(&st, ts::SOLVE_DT, 0.0, 12.0, wind);
        t.path(&p1);
        t.path(&p2);
        t.path(&p3);
        for dd in [dist, dist * 0.5, dist * 2.0, 1000.0] {
            match ts::crossing(&p1, tp, heading, dd) {
                None => t.n(0),
                Some(c) => {
                    t.n(2);
                    t.f(c.0);
                    t.v(c.1);
                }
            }
            t.path(&ts::to_crossing(&p1, tp, heading, dd));
            t.b(ts::dips(&p1, tp, heading, dd));
            t.b(ts::dips(&p2, tp, heading, dd));
            t.b(ts::backs(&p1, tp, heading));
            t.b(ts::backs(&p3, tp, heading));
        }
        t.f(ts::tilt_late(&st, bf));
        t.f(ts::tilt_late(&st, "hammer"));
        let ps = ts::power_state_d(tp, heading, bf, spd, dist, more_p * 40.0 - 10.0);
        t.state(&ps);
        let pp = ts::power_fly_(&ps, tp, dist);
        t.path(&pp);
        t.b(ts::power_out_(&pp, tp, dist));
        t.state(&ts::power_state(tp, heading, pf, spd, dist, anhyz, 12.0, -1.0));
    }
    format!("case {k} {}", t.0.join(" "))
}

#[test]
fn throw_solver_matches_godot() {
    let text = std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/../../tools/godot/corpus/throw_corpus.txt")).unwrap();
    let mut r = GdRng::with_seed(777);
    let (mut values, mut bad) = (0usize, 0usize);
    for (k, line) in text.lines().enumerate() {
        let mine = do_case(&mut r, k as i64);
        values += line.split(' ').count();
        if mine != line {
            let (a, b): (Vec<&str>, Vec<&str>) = (mine.split(' ').collect(), line.split(' ').collect());
            let i = (0..a.len().min(b.len())).find(|&i| a[i] != b[i]).unwrap_or(a.len().min(b.len()));
            if bad == 0 {
                eprintln!("first mismatch: case {k} (m{}) token {i}: rust {:?} godot {:?} (counts {} vs {})", k % 12, a.get(i), b.get(i), a.len(), b.len());
            }
            bad += 1;
        }
    }
    ts::set(|s| *s = ts::ST_DEFAULT);
    df::set_rigid(true);
    eprintln!("{values} values checked");
    assert_eq!(bad, 0, "{bad} cases differ");
}
