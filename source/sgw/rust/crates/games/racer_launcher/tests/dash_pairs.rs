// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use racer_launcher::charts::scene_of;
use racer_launcher::dashmodel::DashModel;
use racer_launcher::dashview::View;
use racer_launcher::shot;
use racer_launcher::ui::{DashState, DashWindow};
use racer_telem::stream::{self as wire, Packet};
use slint::ComponentHandle;

fn packets() -> Vec<Vec<u8>> {
    if let Ok(f) = std::env::var("RACER_DASH_REPLAY") {
        let d = std::fs::read(f).unwrap();
        let (mut i, mut out) = (0, vec![]);
        while i + 4 <= d.len() {
            let n = u32::from_le_bytes([d[i], d[i + 1], d[i + 2], d[i + 3]]) as usize;
            i += 4;
            out.push(d[i..i + n].to_vec());
            i += n;
        }
        return out;
    }
    let names = wire::names();
    let mut out = vec![wire::schema_packet("monza", "lotus", "x.setup")];
    for k in 0..300 {
        let mut v = vec![f32::NAN; names.len()];
        let mut put = |n: &str, x: f32| v[names.iter().position(|a| a == n).unwrap()] = x;
        put("t", k as f32 / 25.0); put("speed", 30.0 + (k % 40) as f32); put("rpm", 4000.0 + 15.0 * (k % 300) as f32); put("gear", 3.0);
        put("throttle", 0.7); put("brake", 0.0); put("ay", 9.0 * (k as f32 / 15.0).sin()); put("laptime", k as f32 / 25.0); put("laps", 0.0);
        out.push(wire::data_packet(&v));
    }
    out
}

fn feed(m: &mut DashModel, pk: &[Vec<u8>], upto: u64) {
    for b in pk {
        match wire::parse(b) {
            Some(Packet::Schema { track, car, setup, names }) => m.feed_schema(&track, &car, &setup, &names),
            Some(Packet::Data(v)) => m.feed_data(&v),
            Some(Packet::Trainer(t)) => m.feed_trainer(&t),
            Some(Packet::Map(b)) => m.feed_map(&b),
            _ => {}
        }
        if m.n >= upto { break }
    }
}

#[test]
fn the_window_draws_the_recorded_stream() {
    let (w, h) = (1024u32, 784u32);
    let win = shot::install(w, h);
    let dw = DashWindow::new().unwrap();
    dw.show().unwrap();
    let pk = packets();
    let upto: u64 = std::env::var("RACER_DASH_UPTO").ok().and_then(|v| v.parse().ok()).unwrap_or(250);
    let states = [("A", 0, 0, false, 0, 0), ("B", 1, 1, true, 0, 0), ("C", 3, 2, false, 0, 0), ("D", 5, 3, false, 0, 0), ("E", 0, 4, true, 1, 3), ("F", 2, 0, false, 0, 0), ("G", 4, 0, false, 0, 0)];
    let mut sizes = vec![];
    for (name, left, tech, avg, rec, page) in states {
        let mut m = DashModel::new();
        m.avg_mode = avg;
        m.rec_mode = rec;
        m.dash_page = page;
        m.left = left;
        m.tech = tech;
        feed(&mut m, &pk, upto);
        let (p, hot) = View::new(&m, 1024.0, 768.0, true).paint();
        assert!(hot.len() >= 3, "the click areas: titles, page, Avg.");
        let g = dw.global::<DashState>();
        g.set_status(format!("{} \u{b7} {} \u{b7} {} samples", m.track, m.car, m.n).into());
        g.set_scene(scene_of(&p));
        let rgb = shot::render(&win, w, h);
        let (colours, share) = shot::busyness(&rgb);
        assert!(colours > 60 && share > 0.5, "state {name}: {colours} colours, {share} busy");
        sizes.push(rgb.len());
        if let Ok(dir) = std::env::var("RACER_SHOT_DIR") {
            let mut v = format!("P6\n{w} {h}\n255\n").into_bytes();
            v.extend_from_slice(&rgb);
            std::fs::write(format!("{dir}/rs_{name}.ppm"), v).unwrap();
        }
    }
    assert_eq!(sizes.len(), 7);
}

#[test]
fn clicks_and_keys_cycle_the_modules() {
    use racer_launcher::dashview::Hot;
    let mut m = DashModel::new();
    feed(&mut m, &packets(), 20);
    let (_, hot) = View::new(&m, 1024.0, 768.0, true).paint();
    let find = |k: Hot| hot.iter().find(|(_, h)| *h == k).map(|(r, _)| *r);
    assert!(find(Hot::NextLeft).is_some() && find(Hot::NextTech).is_some() && find(Hot::NextPage).is_some() && find(Hot::ToggleAvg).is_some());
    let l = find(Hot::NextLeft).unwrap();
    let t = find(Hot::NextTech).unwrap();
    assert!(l[0] < 100.0 && t[0] > 400.0);
}
