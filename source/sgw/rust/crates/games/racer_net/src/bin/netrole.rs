// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use racer_net::*;
use std::time::{Duration, Instant};

fn e(k: &str, d: &str) -> String {
    std::env::var(k).unwrap_or_else(|_| d.to_string())
}

fn main() {
    let role = e("ROLE", "");
    let port: u16 = e("PORT", "0").parse().unwrap();
    let peerp: u16 = e("PEER", "0").parse().unwrap();
    let id: u8 = e("ID", "2").parse().unwrap();
    let car: u8 = e("CAR", "255").parse().unwrap();
    let dur: f64 = e("DUR", "3").parse().unwrap();
    let cfg = Config::from_env();
    let host = role == "host";
    let mut l = NetLink::open(port, if host { None } else { Some(("127.0.0.1", peerp)) }, &cfg).expect("open");
    l.car = car;
    println!("READY");
    let mut go = String::new();
    let _ = std::io::stdin().read_line(&mut go);
    let t0 = Instant::now();
    let (mut tk, mut ts) = (-1.0f64, -1.0f64);
    let mut tick = 0u32;
    while t0.elapsed().as_secs_f64() < dur {
        let t = t0.elapsed().as_secs_f64();
        l.poll(64);
        if host {
            if t - ts >= 0.1 {
                ts = t;
                tick += 100;
                l.send_pose(1, tick, [100.0, 1.0, 2.0, 0.5, 30.0, 0.1], car);
                l.send_pose(AI_ID0, tick, [200.0, 1.0, 2.0, 0.5, 30.0, 0.1], 1);
                l.send_pose(AI_ID0 + 1, tick, [300.0, 1.0, 2.0, 0.5, 30.0, 0.1], 2);
            }
        } else if t < 1.5 {
            if t - tk >= 0.5 {
                tk = t;
                l.send_pose(l.myid_or(id), KNOCK_TICK, [0.0; 6], car);
            }
        } else if t - ts >= 0.1 {
            ts = t;
            tick += 100;
            l.send_pose(l.myid_or(id), tick, [10.0 * id as f64, 1.0, 2.0, 0.5, 20.0, 0.2], car);
        }
        std::thread::sleep(Duration::from_millis(20));
    }
    l.poll(64);
    println!("SUMMARY role={role} asked={id}");
    println!("myid={}", l.myid);
    println!("rx_any={} dropped_any={} skew_any={} pwbad_any={} relayed_any={}", l.rx > 0, l.dropped > 0, l.skew > 0, l.pwbad > 0, l.relayed > 0);
    println!("refused={}", l.refused);
    println!("status={}", l.status_text(l.now()));
    let mut ids: Vec<_> = l.idof.iter().collect();
    ids.sort_by_key(|(k, _)| k.1);
    for (k, v) in ids {
        println!("idof port={} id={}", k.1, v);
    }
    for (rid, p) in l.remote_poses() {
        println!(
            "remote id={} car={} knock={} pose={}",
            rid,
            p.car,
            p.tick == KNOCK_TICK,
            [p.x, p.y, p.z, p.yaw, p.v, p.steer].map(|x| format!("{x:.3}")).join(",")
        );
    }
    let mut peers: Vec<String> = l.peers.iter().map(|(h, p)| format!("{h}:{p}")).collect();
    peers.sort();
    println!("peers={}", peers.join(","));
}
