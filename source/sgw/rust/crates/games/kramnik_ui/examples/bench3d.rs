// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use kramnik_ui::board3d::Scene;
use std::time::Instant;

fn main() {
    let (w, h) = (1600u32, 960u32);
    let mut b = [0u8; 64];
    for i in 0..8 {
        b[8 + i] = 12;
        b[48 + i] = 6;
    }
    let back = [4u8, 2, 3, 5, 6, 3, 2, 4];
    for i in 0..8 {
        b[i] = back[i] + 6;
        b[56 + i] = back[i];
    }
    let mut s = Scene::new();
    s.on = true;
    s.set_position(b, None, true);
    let _ = s.render(w, h, 1);
    for ss in [2u32, 1] {
        let n = 5;
        let t = Instant::now();
        for _ in 0..n {
            let _ = s.render(w, h, ss);
        }
        println!("still {w}x{h} ss={ss}: {:.1} ms/frame", t.elapsed().as_secs_f64() * 1000.0 / n as f64);
    }
    let mut b2 = b;
    b2[36] = b2[52];
    b2[52] = 0;
    s.set_position(b2, Some((52, 36)), true);
    let t = Instant::now();
    let mut frames = 0;
    while s.animating() {
        let _ = s.render(w, h, 1);
        frames += 1;
    }
    let el = t.elapsed().as_secs_f64();
    println!("flight {w}x{h}: {frames} frames in {:.0} ms = {:.1} fps", el * 1000.0, frames as f64 / el);
    s.skip_anim();
    for i in 0..8 {
        s.yaw = -20.0 + i as f32;
        let _ = s.render(w, h, 1);
    }
    let n = 60;
    let t = Instant::now();
    for i in 0..n {
        s.yaw = i as f32 * 2.0;
        s.zoom = 1.0 - 0.01 * (i % 20) as f32;
        let _ = s.render(w, h, 1);
    }
    let ms = t.elapsed().as_secs_f64() * 1000.0 / n as f64;
    println!("turning {w}x{h} ss=1: {ms:.1} ms/frame = {:.1} fps", 1000.0 / ms);
    let (w2, h2) = (1500u32, 900u32);
    let t = Instant::now();
    for i in 0..n {
        s.yaw = 100.0 + i as f32 * 2.0;
        let _ = s.render(w2, h2, 1);
    }
    let ms = t.elapsed().as_secs_f64() * 1000.0 / n as f64;
    println!("turning {w2}x{h2} ss=1 (the window's cap): {ms:.1} ms/frame = {:.1} fps", 1000.0 / ms);
}
