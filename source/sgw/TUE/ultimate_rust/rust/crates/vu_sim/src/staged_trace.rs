// SPDX-License-Identifier: MPL-2.0

use crate::demo::DemoPlay;
use crate::intro::IntroPlay;
use crate::match_::{Match, DT};
use crate::var::PId;
use vu_gd::*;

fn v(o: &mut Vec<u8>, x: Vec3) {
    o.extend_from_slice(&x.x.to_le_bytes());
    o.extend_from_slice(&x.y.to_le_bytes());
    o.extend_from_slice(&x.z.to_le_bytes());
}
fn s(o: &mut Vec<u8>, x: &str) {
    o.extend_from_slice(&(x.len() as u16).to_le_bytes());
    o.extend_from_slice(x.as_bytes());
}
fn f(o: &mut Vec<u8>, x: f64) {
    o.extend_from_slice(&x.to_le_bytes());
}
fn n(o: &mut Vec<u8>, x: i64) {
    o.extend_from_slice(&x.to_le_bytes());
}
fn b(o: &mut Vec<u8>, x: bool) {
    o.push(x as u8);
}
fn pid(m: &Match, p: Option<PId>) -> i64 {
    match p {
        None => -1,
        Some(p) => m.pl[p].team * 7 + m.pl[p].idx,
    }
}

pub enum Script {
    Demo(DemoPlay),
    Intro(IntroPlay),
}

pub fn record(m: &Match, tick: i32, script: &Script) -> Vec<u8> {
    let mut o = Vec::with_capacity(4096);
    m.trace_record_v1(tick, &mut o);
    for t in 0..2 {
        for &p in &m.teams[t] {
            let q = &m.pl[p];
            s(&mut o, &q.cheer);
            n(&mut o, q.cheer_n);
            f(&mut o, q.lift);
            v(&mut o, q.steer);
            b(&mut o, q.sprint);
            b(&mut o, q.benched);
            v(&mut o, q.cheer_face);
        }
    }
    n(&mut o, m.stats.at("throws").i());
    n(&mut o, m.layouts);
    f(&mut o, m.windup_left);
    n(&mut o, m.cannot_catch.len() as i64);
    for p in m.cannot_catch.items() {
        n(&mut o, pid(m, p.p()));
    }
    match &m.release {
        None => b(&mut o, false),
        Some(r) => {
            b(&mut o, true);
            let r = r.borrow();
            f(&mut o, r.speed);
            f(&mut o, r.flight_time);
            v(&mut o, r.arrival);
            n(&mut o, r.path.len() as i64);
        }
    }
    match script {
        Script::Demo(d) => {
            f(&mut o, d.t);
            b(&mut o, d.thrown);
            f(&mut o, d.caught_at);
            b(&mut o, d.done);
            s(&mut o, &d.failed);
            v(&mut o, d.nail);
            f(&mut o, d.bows[0]);
            f(&mut o, d.bows[1]);
            s(&mut o, &d.caption());
        }
        Script::Intro(i) => {
            f(&mut o, i.t);
            f(&mut o, i.pre);
            f(&mut o, i.after);
            f(&mut o, i.walked);
            f(&mut o, i.laid_out);
            f(&mut o, i.huck_at);
            f(&mut o, i.pile_next);
            v(&mut o, i.pile_at);
            s(&mut o, &i.stage);
            b(&mut o, i.frozen);
            b(&mut o, i.done);
            s(&mut o, &i.failed);
            n(&mut o, i.divers);
            n(&mut o, i.piled.len() as i64);
            n(&mut o, i.bench_placed);
            n(&mut o, i.bench_kneel);
            n(&mut o, i.throws.len() as i64);
            n(&mut o, i.runs.len() as i64);
            n(&mut o, pid(m, i.pass_to));
            n(&mut o, pid(m, i.off_balance));
            n(&mut o, i.chase.len() as i64);
            f(&mut o, i.lead());
            s(&mut o, &i.caption(m));
            n(&mut o, i.bench.len() as i64);
            for q in &i.bench {
                v(&mut o, q.pos);
                v(&mut o, q.vel);
                v(&mut o, q.goal);
                s(&mut o, &q.cheer);
                n(&mut o, q.cheer_n);
                f(&mut o, q.lift);
                f(&mut o, q.energy);
            }
        }
    }
    o
}

pub fn run(kind: &str, seed: i64, human: i64, ticks: i32, mut sink: impl FnMut(i32, &[u8])) -> (i32, bool, String) {
    let mut m = Match::new(seed, human);
    m.async_ai = false;
    let mut script = if kind == "demo" {
        let mut d = DemoPlay::new();
        d.setup(&mut m);
        Script::Demo(d)
    } else {
        let mut i = IntroPlay::new();
        i.setup(&mut m);
        Script::Intro(i)
    };
    let mut ran = 0;
    for t in 0..ticks {
        let steps = match &mut script {
            Script::Demo(d) => {
                d.tick(&mut m, DT);
                d.sim_steps()
            }
            Script::Intro(i) => {
                i.tick(&mut m, DT);
                i.sim_steps()
            }
        };
        if steps {
            m.step(DT);
        }
        sink(t, &record(&m, t, &script));
        ran += 1;
        let done = match &script {
            Script::Demo(d) => d.done,
            Script::Intro(i) => i.done,
        };
        if done {
            match &mut script {
                Script::Demo(d) => d.restore(&mut m),
                Script::Intro(i) => i.restore(&mut m),
            }
            sink(-1, &record(&m, -1, &script));
            break;
        }
    }
    match &script {
        Script::Demo(d) => (ran, d.done, d.failed.clone()),
        Script::Intro(i) => (ran, i.done, i.failed.clone()),
    }
}

pub fn sha256(data: &[u8]) -> [u8; 32] {
    const K: [u32; 64] = [
        0x428a2f98, 0x71374491, 0xb5c0fbcf, 0xe9b5dba5, 0x3956c25b, 0x59f111f1, 0x923f82a4, 0xab1c5ed5, 0xd807aa98, 0x12835b01,
        0x243185be, 0x550c7dc3, 0x72be5d74, 0x80deb1fe, 0x9bdc06a7, 0xc19bf174, 0xe49b69c1, 0xefbe4786, 0x0fc19dc6, 0x240ca1cc,
        0x2de92c6f, 0x4a7484aa, 0x5cb0a9dc, 0x76f988da, 0x983e5152, 0xa831c66d, 0xb00327c8, 0xbf597fc7, 0xc6e00bf3, 0xd5a79147,
        0x06ca6351, 0x14292967, 0x27b70a85, 0x2e1b2138, 0x4d2c6dfc, 0x53380d13, 0x650a7354, 0x766a0abb, 0x81c2c92e, 0x92722c85,
        0xa2bfe8a1, 0xa81a664b, 0xc24b8b70, 0xc76c51a3, 0xd192e819, 0xd6990624, 0xf40e3585, 0x106aa070, 0x19a4c116, 0x1e376c08,
        0x2748774c, 0x34b0bcb5, 0x391c0cb3, 0x4ed8aa4a, 0x5b9cca4f, 0x682e6ff3, 0x748f82ee, 0x78a5636f, 0x84c87814, 0x8cc70208,
        0x90befffa, 0xa4506ceb, 0xbef9a3f7, 0xc67178f2,
    ];
    let mut h: [u32; 8] = [0x6a09e667, 0xbb67ae85, 0x3c6ef372, 0xa54ff53a, 0x510e527f, 0x9b05688c, 0x1f83d9ab, 0x5be0cd19];
    let mut msg = data.to_vec();
    msg.push(0x80);
    while msg.len() % 64 != 56 {
        msg.push(0);
    }
    msg.extend_from_slice(&((data.len() as u64) * 8).to_be_bytes());
    for chunk in msg.chunks(64) {
        let mut w = [0u32; 64];
        for i in 0..16 {
            w[i] = u32::from_be_bytes([chunk[4 * i], chunk[4 * i + 1], chunk[4 * i + 2], chunk[4 * i + 3]]);
        }
        for i in 16..64 {
            let s0 = w[i - 15].rotate_right(7) ^ w[i - 15].rotate_right(18) ^ (w[i - 15] >> 3);
            let s1 = w[i - 2].rotate_right(17) ^ w[i - 2].rotate_right(19) ^ (w[i - 2] >> 10);
            w[i] = w[i - 16].wrapping_add(s0).wrapping_add(w[i - 7]).wrapping_add(s1);
        }
        let mut x = h;
        for i in 0..64 {
            let s1 = x[4].rotate_right(6) ^ x[4].rotate_right(11) ^ x[4].rotate_right(25);
            let ch = (x[4] & x[5]) ^ (!x[4] & x[6]);
            let t1 = x[7].wrapping_add(s1).wrapping_add(ch).wrapping_add(K[i]).wrapping_add(w[i]);
            let s0 = x[0].rotate_right(2) ^ x[0].rotate_right(13) ^ x[0].rotate_right(22);
            let maj = (x[0] & x[1]) ^ (x[0] & x[2]) ^ (x[1] & x[2]);
            let t2 = s0.wrapping_add(maj);
            x[7] = x[6];
            x[6] = x[5];
            x[5] = x[4];
            x[4] = x[3].wrapping_add(t1);
            x[3] = x[2];
            x[2] = x[1];
            x[1] = x[0];
            x[0] = t1.wrapping_add(t2);
        }
        for i in 0..8 {
            h[i] = h[i].wrapping_add(x[i]);
        }
    }
    let mut out = [0u8; 32];
    for i in 0..8 {
        out[4 * i..4 * i + 4].copy_from_slice(&h[i].to_be_bytes());
    }
    out
}

pub fn digest16(data: &[u8]) -> String {
    sha256(data)[..8].iter().map(|x| format!("{x:02x}")).collect()
}
