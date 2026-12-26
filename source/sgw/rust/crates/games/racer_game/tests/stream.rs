// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use racer_launcher::dash::Dash;
use std::path::PathBuf;
use std::process::{Command, Stdio};

fn home() -> PathBuf { PathBuf::from(std::env::var("HOME").unwrap_or_else(|_| ".".into())) }

#[test]
fn the_dashboard_receives_what_racer_sent() {
    let data = std::env::var("RACER_DATA").map(PathBuf::from).unwrap_or_else(|_| home().join("sgw/SAT/jrpkg/data/gamedata"));
    if !data.exists() { eprintln!("stream proof SKIPPED: no game data root (RACER_DATA)"); return; }
    let tmp = std::env::temp_dir().join(format!("racer_stream_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&tmp);
    std::fs::create_dir_all(&tmp).unwrap();
    let mut dash = Dash::listen(0).expect("a free loopback port");
    dash.keep = Some(vec![]);
    let log = tmp.join("sent.log");
    let mut child = Command::new(env!("CARGO_BIN_EXE_racer"))
        .args(["--smoke", "--drive", "auto", "--track", "watglen", "--laps", "1", "--ai", "2", "--data"]).arg(&data)
        .env_clear().env("PATH", std::env::var("PATH").unwrap_or_default()).env("SGW_OFF", "1")
        .env("SIM_RACING_DIR", tmp.join("sim")).env("RACER_GAME_DIR", tmp.join("game")).env("RACER_CAL_DIR", tmp.join("cal"))
        .env("JM_TELEMETRY", "1").env("JM_TELEMETRY_PORT", dash.port.to_string()).env("JM_TELEMETRY_LOG", &log)
        .stdout(Stdio::piped()).stderr(Stdio::piped()).spawn().expect("racer");
    let t0 = std::time::Instant::now();
    let mut quiet = 0;
    loop {
        let got = dash.poll();
        let done = child.try_wait().unwrap().is_some();
        if done { quiet = if got == 0 { quiet + 1 } else { 0 }; }
        if (done && quiet > 20) || t0.elapsed().as_secs() > 240 { break; }
        std::thread::sleep(std::time::Duration::from_millis(10));
    }
    let out = child.wait_with_output().unwrap();
    let (so, se) = (String::from_utf8_lossy(&out.stdout), String::from_utf8_lossy(&out.stderr));
    assert!(so.contains("smoke ok"), "racer smoke: {so}\n{se}");
    assert!(se.contains("telemetry stream on"), "the stream announced itself: {se}");
    let sent: Vec<Vec<u32>> = std::fs::read_to_string(&log).expect("sent log").lines().map(|l| l.split(',').map(|h| u32::from_str_radix(h, 16).unwrap()).collect()).collect();
    let got: Vec<Vec<u32>> = dash.keep.take().unwrap().iter().map(|r| r.iter().map(|v| v.to_bits()).collect()).collect();
    println!("stream proof: {} samples sent, {} received, {} fields each; track {} car {}", sent.len(), got.len(), sent[0].len(), dash.track, dash.car);
    assert!(sent.len() > 100, "a 5 s session at 25 Hz: {} samples", sent.len());
    assert_eq!(sent.len(), got.len(), "every datagram arrived");
    assert_eq!(sent, got, "the values received are the values sent, bit for bit");
    assert!(dash.ended, "the end packet arrived");
    assert_eq!(dash.names.len(), sent[0].len());
    let col = |n: &str| -> Vec<f32> { let i = dash.names.iter().position(|x| x == n).unwrap(); dash.history.iter().map(|r| r[i]).collect() };
    let _ = col;
    let i = |n: &str| dash.names.iter().position(|x| x == n).unwrap();
    let (t, v, seq) = (i("t"), i("speed"), i("seq"));
    let all: Vec<Vec<f32>> = got.iter().map(|r| r.iter().map(|b| f32::from_bits(*b)).collect()).collect();
    assert!(all.windows(2).all(|w| w[1][t] > w[0][t] && w[1][seq] == w[0][seq] + 1.0));
    assert!(all.last().unwrap()[v] > 1.0, "the car moved: {} m/s", all.last().unwrap()[v]);
    let _ = std::fs::remove_dir_all(&tmp);
}

#[test]
fn the_game_gets_the_windows_commands_and_sends_map_and_trainer() {
    let data = std::env::var("RACER_DATA").map(PathBuf::from).unwrap_or_else(|_| home().join("sgw/SAT/jrpkg/data/gamedata"));
    if !data.exists() { eprintln!("command proof SKIPPED: no game data root (RACER_DATA)"); return; }
    let tmp = std::env::temp_dir().join(format!("racer_cmd_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&tmp);
    std::fs::create_dir_all(&tmp).unwrap();
    let mut dash = Dash::listen(0).expect("a free loopback port");
    let cport = { let s = std::net::UdpSocket::bind("127.0.0.1:0").unwrap(); s.local_addr().unwrap().port() };
    dash.cmd_dest = std::net::SocketAddr::from(([127, 0, 0, 1], cport));
    let child = Command::new(env!("CARGO_BIN_EXE_racer"))
        .args(["--smoke", "--drive", "auto", "--track", "watglen", "--laps", "1", "--ai", "2", "--data"]).arg(&data)
        .env_clear().env("PATH", std::env::var("PATH").unwrap_or_default()).env("SGW_OFF", "1")
        .env("SIM_RACING_DIR", tmp.join("sim")).env("RACER_GAME_DIR", tmp.join("game")).env("RACER_CAL_DIR", tmp.join("cal"))
        .env("JM_TELEMETRY", "1").env("JM_TELEMETRY_PORT", dash.port.to_string()).env("JM_TELEMETRY_CMD_PORT", cport.to_string())
        .stdout(Stdio::piped()).stderr(Stdio::piped()).spawn().expect("racer");
    let mut child = child;
    let t0 = std::time::Instant::now();
    let mut n = 0;
    loop {
        dash.poll();
        if dash.model.trainer.is_some() && n % 10 == 0 {
            dash.send_cmd(&format!("v1|go|{}", 1 + n / 10 % 3));
        }
        n += 1;
        if child.try_wait().unwrap().is_some() || t0.elapsed().as_secs() > 240 { break; }
        std::thread::sleep(std::time::Duration::from_millis(10));
    }
    let out = child.wait_with_output().unwrap();
    let (so, se) = (String::from_utf8_lossy(&out.stdout), String::from_utf8_lossy(&out.stderr));
    assert!(so.contains("smoke ok"), "racer smoke: {so}\n{se}");
    assert!(se.contains("command from the window: v1|go|"), "the game received a JRMC command: {se}");
    println!("game side: {} commands sent, {} lines of 'command from the window'", dash.sent.len(), se.matches("command from the window").count());
    let tr = dash.model.trainer.clone().expect("the game sent JRMT");
    assert!(!tr.allowed && tr.pts.len() == 1 && tr.pts[0].0 == "Pit lane", "no trainer in this game: allowed=0");
    let mp = dash.model.map.clone().expect("the game sent JRMG");
    assert!(mp.xy.len() > 50 && mp.l > 500.0, "the track's map: {} points, lap {} m", mp.xy.len(), mp.l);
    let _ = std::fs::remove_dir_all(&tmp);
}
