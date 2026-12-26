// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use racer_launcher::dash::Dash;
use racer_launcher::dashlog::fmt_g5;
use racer_telem::stream as wire;
use std::net::UdpSocket;
use std::time::Duration;

fn sim_dir() -> std::path::PathBuf {
    let d = std::env::var("SIM_RACING_DIR").unwrap_or_else(|_| {
        let t = std::env::temp_dir().join(format!("racer_dash_trainer_{}", std::process::id()));
        eprintln!("dash_trainer: no SIM_RACING_DIR: the scratch folder {}", t.display());
        t.display().to_string()
    });
    assert!(!d.contains("sgw/Sim Racing") && !d.contains(".config/juliaRacer"), "not a player folder: {d}");
    std::path::PathBuf::from(d)
}

fn sample(names: &[String], t: f32, laps: f32, last: f32) -> Vec<f32> {
    let mut v = vec![f32::NAN; names.len()];
    let mut put = |n: &str, x: f32| v[names.iter().position(|a| a == n).unwrap()] = x;
    put("t", t); put("speed", 30.5); put("rpm", 4321.987); put("gear", 3.0); put("laps", laps); put("lastlap", last); put("lapdist", 1234.5);
    put("x", 100.0); put("z", -50.0); put("nsec", 3.0); put("sl1", 20.0); put("sl2", 25.0); put("sl3", 22.0); put("fuel", 40.0); put("ay", 0.00001234);
    v
}

fn pump(d: &mut Dash) { std::thread::sleep(Duration::from_millis(60)); d.poll(); }

#[test]
fn trainer_list_and_track_map_are_parsed() {
    let mut d = Dash::listen(0).unwrap();
    let tx = UdpSocket::bind("127.0.0.1:0").unwrap();
    let send = |b: &[u8]| { tx.send_to(b, ("127.0.0.1", d.port)).unwrap(); };
    let pts = vec![("Pit lane".to_string(), 0.0, String::new()), ("Karussell".to_string(), 1234.4, "Sec A".to_string()), ("Hatzenbach".to_string(), 3000.0, "Sec B".to_string())];
    send(&wire::trainer_packet(true, 2, &pts));
    let xz: Vec<(f64, f64)> = (0..100).map(|i| { let a = i as f64 / 100.0 * std::f64::consts::TAU; (300.0 * a.cos(), 200.0 * a.sin()) }).collect();
    send(&wire::map_packet(3700.0, &[0.0, 1000.0, 2400.0], &xz));
    pump(&mut d);
    let tr = d.model.trainer.clone().expect("trainer");
    assert!(tr.allowed && tr.armed == 2 && tr.pts.len() == 3);
    assert_eq!(tr.pts[1], ("Karussell".to_string(), 1234.0, "Sec A".to_string()));
    let mp = d.model.map.clone().expect("map");
    assert_eq!((mp.l, mp.secs.len(), mp.xy.len()), (3700.0, 3, 100));
    assert!((mp.s[99] + 1.0 - 3700.0).abs() < 60.0 && mp.s[0] == 0.0, "arc length rescaled to the lap: {}", mp.s[99]);
    let q = d.model.map_at(0.0).unwrap();
    assert!((q.0 - 300.0).abs() < 1e-3 && q.1.abs() < 1e-3);
    assert_eq!(d.model.map_at(3700.0), d.model.map_at(0.0));
    assert_eq!(d.model.trainer_next(), Some(3));
    d.model.feed_trainer("v2|1|1|x@1@");
    assert_eq!(d.model.trainer.as_ref().unwrap().pts.len(), 3);
}

#[test]
fn the_csv_has_the_pythons_columns_and_a_lap_list() {
    let dir = sim_dir().join("csv_test");
    let _ = std::fs::remove_dir_all(&dir);
    let mut d = Dash::listen(0).unwrap();
    d.log.logdir = dir.clone();
    let tx = UdpSocket::bind("127.0.0.1:0").unwrap();
    let names = wire::names();
    tx.send_to(&wire::schema_packet("nurburgring", "lotus", "x.setup"), ("127.0.0.1", d.port)).unwrap();
    pump(&mut d);
    d.key("log");
    assert!(d.model.logging && d.log.active(), "Ctrl-L starts the file");
    for k in 0..6 {
        let (laps, last) = if k < 3 { (0.0, f32::NAN) } else { (1.0, 85.5) };
        tx.send_to(&wire::data_packet(&sample(&names, k as f32 * 0.04, laps, last)), ("127.0.0.1", d.port)).unwrap();
    }
    pump(&mut d);
    d.key("log");
    assert!(!d.log.active() && !d.model.logging);
    let path = d.log.path.clone().unwrap();
    assert!(path.starts_with(&dir) && path.file_name().unwrap().to_string_lossy().starts_with("telemetry_nurburgring_"));
    let csv = std::fs::read_to_string(&path).unwrap();
    let lines: Vec<&str> = csv.lines().collect();
    assert_eq!(lines[0], "# Sim Racing telemetry log  track=nurburgring  car=lotus  setup=x.setup");
    assert_eq!(lines[1], names.join(","), "the columns are the stream's schema, as the Python writes them");
    assert_eq!(lines.len(), 2 + 6);
    let row: Vec<&str> = lines[2].split(',').collect();
    assert_eq!(row.len(), names.len());
    let at = |n: &str| row[names.iter().position(|a| a == n).unwrap()];
    assert_eq!((at("speed"), at("rpm"), at("gear"), at("fuel"), at("ay"), at("lastlap")), ("30.5", "4322", "3", "40", "1.234e-05", "nan"));
    assert_eq!(fmt_g5(30.5), "30.5");
    let laps = std::fs::read_to_string(path.with_file_name(format!("{}_laps.txt", path.file_stem().unwrap().to_string_lossy()))).unwrap();
    assert!(laps.contains("Track=nurburgring\nCar=lotus\nSetupName=x.setup\nAvgFuelByLap=-1\n"), "{laps}");
    assert!(laps.contains("lap1=85.500;20.000;25.000;22.000"), "{laps}");
    assert!(d.note.as_ref().is_some_and(|(s, _)| s.starts_with("log saved: telemetry_")));
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn commands_reach_a_listener_on_the_command_port() {
    let mut d = Dash::listen(0).unwrap();
    assert_eq!(d.cmd_dest.port(), d.port + 1, "the command port is the data port + 1");
    let listener = UdpSocket::bind("127.0.0.1:0").unwrap();
    listener.set_read_timeout(Some(Duration::from_millis(500))).unwrap();
    d.cmd_dest = listener.local_addr().unwrap();
    let tx = UdpSocket::bind("127.0.0.1:0").unwrap();
    let pts: Vec<(String, f64, String)> = (0..4).map(|i| (format!("P{i}"), i as f64 * 500.0, String::new())).collect();
    tx.send_to(&wire::trainer_packet(true, 0, &pts), ("127.0.0.1", d.port)).unwrap();
    pump(&mut d);
    let mut got = vec![];
    let mut recv = |l: &UdpSocket| { let mut b = [0u8; 300]; let n = l.recv(&mut b).unwrap(); String::from_utf8_lossy(&b[..n]).to_string() };
    d.trainer_go(3);
    got.push(recv(&listener));
    d.key("next");
    got.push(recv(&listener));
    assert_eq!(d.model.left, 2);
    d.key("again");
    got.push(recv(&listener));
    tx.send_to(&wire::key_packet("ctrln"), ("127.0.0.1", d.port)).unwrap();
    pump(&mut d);
    assert!(d.take_game_keys() && d.model.keys_rx == 1);
    got.push(recv(&listener));
    assert_eq!(got, ["JRMCv1|go|3", "JRMCv1|go|4", "JRMCv1|again", "JRMCv1|go|1"]);
    assert_eq!(d.sent.len(), 4);
    let l0 = d.model.left;
    tx.send_to(&wire::key_packet("shifttab"), ("127.0.0.1", d.port)).unwrap();
    pump(&mut d);
    d.take_game_keys();
    assert_eq!(d.model.left, (l0 + 1) % 7);
    d.trainer_go(9);
    assert_eq!(d.sent.len(), 4);
}
