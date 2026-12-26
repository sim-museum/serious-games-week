// SPDX-License-Identifier: MPL-2.0

use vu_gd::*;
use vu_sim::disc_flight::{self as df, State};
use vu_sim::throw_solver as ts;

const MPH: f64 = 0.44704;

fn release(kind: &str, dist: f64) -> State {
    df::set_rigid(true);
    ts::set(|s| {
        s.wind = Vec3::ZERO;
        s.wind_tilt = Vec3::ZERO;
    });
    let from = Vec3::new(0.0, 0.0, 0.0);
    let to = Vec3::new(0.0, 0.0, -dist);
    let r = match kind {
        "hammer" => ts::solve_hammer(from, to, false, false, 0.0),
        _ => ts::solve(from, to, kind, false, false),
    };
    let b = r.borrow();
    assert!(b.reachable, "{kind} {dist} m: not reachable in still air");
    let s = b.state.as_ref().expect("a release state").borrow().copy();
    s
}

fn carry(s0: &State, wind: Vec3, h: f64) -> f64 {
    let path = df::simulate(s0, 1.0 / 120.0, h, 12.0, wind);
    let (_, end) = path.last().copied().unwrap();
    -(end.z as f64 - s0.pos.z as f64)
}

#[test]
#[ignore]
fn same_release_table() {
    let kinds: [(&str, f64); 5] = [("backhand", 40.0), ("forehand", 40.0), ("hammer", 30.0), ("scoober", 14.0), ("cloud", 18.0)];
    println!("{:<10} {:>6} | {:>14} | {:>14} {:>14} | {:>14} {:>14} | {:>14} {:>14}", "kind", "aim", "still gnd/1.3m", "+5mph down", "-5mph up", "+10 down", "-10 up", "+15 down", "-15 up");
    for (kind, dist) in kinds {
        let s0 = release(kind, dist);
        let still = (carry(&s0, Vec3::ZERO, 0.0), carry(&s0, Vec3::ZERO, ts::CATCH_HEIGHT));
        let mut row = format!("{kind:<10} {dist:>6.0} | {:>6.1} {:>6.1} |", still.0, still.1);
        for mph in [5.0, 10.0, 15.0] {
            let w = mph * MPH;
            let down = (carry(&s0, Vec3::new(0.0, 0.0, -w), 0.0), carry(&s0, Vec3::new(0.0, 0.0, -w), ts::CATCH_HEIGHT));
            let up = (carry(&s0, Vec3::new(0.0, 0.0, w), 0.0), carry(&s0, Vec3::new(0.0, 0.0, w), ts::CATCH_HEIGHT));
            row += &format!(" {:>6.1} {:>6.1} {:>6.1} {:>6.1} |", down.0, down.1, up.0, up.1);
            let _ = (down, up);
        }
        println!("{row}");
    }
}

#[test]
fn a_cross_wind_drifts_the_disc_its_way() {
    for (kind, dist) in [("backhand", 40.0), ("forehand", 40.0), ("hammer", 30.0)] {
        let s0 = release(kind, dist);
        let side = |w: f64| {
            let p = df::simulate(&s0, 1.0 / 120.0, 0.0, 12.0, Vec3::new(w, 0.0, 0.0));
            p.last().unwrap().1.x as f64
        };
        let (l, z, r) = (side(-10.0 * MPH), side(0.0), side(10.0 * MPH));
        println!("{kind:<10} cross 10 mph: from the left {:+.1} m, still {:+.1}, from the right {:+.1}", r - z, 0.0, l - z);
        assert!(r > z + 1.0 && l < z - 1.0, "{kind}: {l} {z} {r}");
    }
}

fn reach(kind: &str, wind: f64) -> f64 {
    df::set_rigid(true);
    ts::set(|s| {
        s.wind = Vec3::new(0.0, 0.0, -wind);
        s.wind_tilt = Vec3::new(0.0, 0.0, -wind);
    });
    let mut best = 0.0;
    let mut d = 6.0;
    while d <= 90.0 {
        let to = Vec3::new(0.0, 0.0, -d);
        let r = match kind {
            "hammer" => ts::solve_hammer(Vec3::ZERO, to, false, false, 0.0),
            _ => ts::solve(Vec3::ZERO, to, kind, false, false),
        };
        if r.borrow().reachable {
            best = d;
        }
        d += 1.0;
    }
    ts::set(|s| {
        s.wind = Vec3::ZERO;
        s.wind_tilt = Vec3::ZERO;
    });
    best
}

#[test]
#[ignore]
fn reach_table() {
    for kind in ["backhand", "forehand", "hammer", "scoober", "blade", "cloud", "pull"] {
        let mut row = format!("{kind:<10}");
        for mph in [-15.0, -10.0, -5.0, 0.0, 5.0, 10.0, 15.0] {
            row += &format!(" {:>4.0}", reach(kind, mph * MPH));
        }
        println!("{row}   (reach m: upwind 15 10 5 mph, still, downwind 5 10 15 mph)");
    }
}

#[test]
fn downwind_reaches_further_upwind_is_stunted() {
    for kind in ["backhand", "forehand", "hammer", "scoober", "cloud"] {
        let w = 10.0 * MPH;
        let (up, still, down) = (reach(kind, -w), reach(kind, 0.0), reach(kind, w));
        println!("{kind:<10} reach: upwind 10 mph {up:.0} m, still {still:.0} m, downwind 10 mph {down:.0} m");
        assert!(down > still && still > up, "{kind}: {up} {still} {down}");
        assert!(still - up >= 0.08 * still, "{kind}: upwind not stunted: {up} of {still}");
    }
}
