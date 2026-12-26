// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use racer_launcher::charts::scene_of;
use racer_launcher::dashmodel::DashModel;
use racer_launcher::dashview::View;
use racer_launcher::shot;
use racer_launcher::ui::{DashState, DashWindow};
use racer_telem::stream as wire;
use slint::ComponentHandle;

fn sample(names: &[String], slips: [(f32, f32); 4]) -> Vec<f32> {
    names.iter().map(|n| {
        let wheel = ["FL", "FR", "RL", "RR"].iter().position(|w| n.starts_with(&format!("{w}_")));
        match (n.as_str(), wheel) {
            ("t", _) => 12.0, ("speed", _) => 30.0, ("rpm", _) => 7000.0, ("gear", _) => 3.0, ("tlo", _) => 70.0, ("thi", _) => 100.0,
            (k, Some(i)) if k.ends_with("_kap") => slips[i].0,
            (k, Some(i)) if k.ends_with("_alp") => slips[i].1,
            (k, Some(_)) if k.ends_with("_mu") => 1.0,
            (k, Some(_)) if ["_si", "_sm", "_so", "_ci", "_cm", "_co"].iter().any(|z| k.ends_with(z)) => 85.0,
            _ => f32::NAN,
        }
    }).collect()
}

fn pink_share(rgb: &[u8], w: usize, x0: usize, x1: usize, y0: usize, y1: usize) -> f64 {
    let mut n = 0usize;
    for y in y0..y1 { for x in x0..x1 {
        let p = &rgb[3 * (y * w + x)..3 * (y * w + x) + 3];
        if p[0] > 200 && p[2] > 200 && p[1] < 140 { n += 1; }
    } }
    n as f64 / ((x1 - x0) * (y1 - y0)) as f64
}

#[test]
fn a_tyre_is_pink_while_its_wheel_has_lost_traction_and_not_after() {
    let (w, h) = (1024u32, 800u32);
    let win = shot::install(w, h);
    let dw = DashWindow::new().unwrap();
    dw.show().unwrap();
    let names = wire::names();
    let mut m = DashModel::new();
    m.feed_schema("monza", "lotus", "", &names);
    let mut shot_of = |m: &DashModel| {
        let (p, _) = View::new(m, 1024.0, 768.0, true).paint();
        dw.global::<DashState>().set_scene(scene_of(&p));
        shot::render(&win, w, h)
    };
    let save = |name: &str, rgb: &[u8]| if let Ok(dir) = std::env::var("RACER_SHOT_DIR") {
        let mut v = format!("P6\n{w} {h}\n255\n").into_bytes();
        v.extend_from_slice(rgb);
        std::fs::write(format!("{dir}/{name}.ppm"), v).unwrap();
    };
    m.feed_data(&sample(&names, [(-0.9, 0.0), (-0.05, 0.03), (0.04, 0.05), (0.6, 0.02)]));
    assert_eq!(["FL", "FR", "RL", "RR"].map(|x| m.traction_lost(x)), [true, false, false, true]);
    let lost = shot_of(&m);
    save("pink_tyres_lost", &lost);
    m.feed_data(&sample(&names, [(0.0, 0.05), (0.0, 0.05), (0.02, 0.30), (0.02, 0.30)]));
    assert_eq!(["FL", "FR", "RL", "RR"].map(|x| m.traction_lost(x)), [false, false, true, true]);
    save("pink_tyres_slide", &shot_of(&m));
    m.feed_data(&sample(&names, [(0.0, 0.02); 4]));
    assert!(["FL", "FR", "RL", "RR"].iter().all(|x| !m.traction_lost(x)));
    let back = shot_of(&m);
    save("pink_tyres_restored", &back);
    let (wu, hu) = (w as usize, h as usize);
    let whole = |rgb: &[u8]| pink_share(rgb, wu, 0, wu, 0, hu);
    assert!(whole(&lost) > 0.005, "pink tyres drawn: {}", whole(&lost));
    assert!(whole(&back) < whole(&lost) / 4.0, "no pink once the grip is back: {} vs {}", whole(&back), whole(&lost));
}
