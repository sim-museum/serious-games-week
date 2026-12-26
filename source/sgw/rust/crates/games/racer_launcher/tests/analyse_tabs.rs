// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use racer_launcher::analyse_ui::html_to_text;
use racer_launcher::model::{Drive, World};
use racer_launcher::qsettings::Store;
use racer_launcher::shot;
use racer_launcher::ui::{AnalyseState, App, ReplayState};
use serde_json::Value;
use slint::{ComponentHandle, Model};

fn write_ppm(path: &str, w: u32, h: u32, rgb: &[u8]) {
    let mut v = format!("P6\n{w} {h}\n255\n").into_bytes();
    v.extend_from_slice(rgb);
    std::fs::write(path, v).unwrap();
}

fn fixture_bytes(here: &Path, file: &str) -> Vec<u8> {
    use std::io::Read;
    let gz = std::fs::read(here.join("analyse_tabs").join(format!("{file}.gz"))).unwrap();
    let mut out = vec![];
    flate2::read::GzDecoder::new(&gz[..]).read_to_end(&mut out).unwrap();
    out
}

fn strip_tags(s: &str) -> String {
    let mut out = String::new();
    let mut tag = false;
    for c in s.chars() {
        match c {
            '<' => tag = true,
            '>' => tag = false,
            c if !tag => out.push(c),
            _ => {}
        }
    }
    out
}

#[test]
fn analyse_tabs_fill_from_a_rust_race_in_the_sim_racing_folder() {
    let here = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/oracle");
    let o: Value = serde_json::from_str(&std::fs::read_to_string(here.join("oracle_analyse_tabs.json")).unwrap()).unwrap();
    let file = o["file"].as_str().unwrap();
    let stem = &file[..file.len() - 4];
    let fixture = fixture_bytes(&here, file);

    let tmp = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("analyse_tabs_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&tmp);
    let (jdir, sim) = (tmp.join("juliaracer"), tmp.join("Sim Racing"));
    std::fs::create_dir_all(&jdir).unwrap();
    std::fs::create_dir_all(&sim).unwrap();
    frozen_player_lap_channels_are_rebuilt_from_the_path();
    unsafe {
        std::env::set_var("HOME", tmp.join("home")); std::env::set_var("XDG_CONFIG_HOME", tmp.join("xdg"));
        std::env::set_var("SIM_RACING_DIR", &sim);
        std::env::remove_var("RACER_ANALYSE_AUTO");
    }

    let (w, h) = (1280u32, 820u32);
    let win = shot::install(w, h);
    let wd = World::default();
    let app = App::new(Drive::load(Store::default(), &wd), wd, BTreeMap::new(), tmp.clone(), None, Box::new(|_| Ok(None)));
    app.attach_replays_also(&jdir, vec![sim.clone()]);
    app.win.show().unwrap();
    let shots = std::env::var("RACER_SHOT_DIR").ok();
    let draw = |label: &str| -> Vec<u8> {
        let mut rgb = vec![];
        for _ in 0..8 {
            rgb = shot::render(&win, w, h);
            std::thread::sleep(std::time::Duration::from_millis(60));
        }
        if let Some(d) = &shots {
            write_ppm(&format!("{d}/{label}.ppm"), w, h, &rgb);
        }
        rgb
    };
    let st = app.win.global::<AnalyseState>();

    app.win.set_page("analyse".into());
    draw("rust_0_empty");
    assert!(st.get_heading().contains("No recording"), "empty page heading: {}", st.get_heading());
    assert_eq!(st.get_rows().row_count(), 0);

    app.win.set_page("drive".into());
    draw("rust_drive");
    std::fs::write(sim.join(file), &fixture).unwrap();
    {
        let mut s = app.state.borrow_mut();
        let since = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_secs_f64() - 5.0;
        s.replays.as_mut().unwrap().session_since = Some(since);
        s.child = Some(std::process::Command::new("true").spawn().unwrap());
        s.running = true;
    }
    let t0 = std::time::Instant::now();
    while !app.state.borrow_mut().poll_game() {
        assert!(t0.elapsed().as_secs() < 10, "the game process did not end");
        std::thread::sleep(std::time::Duration::from_millis(20));
    }
    {
        let s = app.state.borrow();
        let r = s.replays.as_ref().unwrap();
        assert_eq!(r.files, vec![file.to_string()], "the race's recording is listed");
        assert_eq!(r.index, Some(0));
        assert!(r.latest.starts_with("The session you just finished"), "{}", r.latest);
        assert_eq!(r.current_jrt().as_deref(), Some(sim.join(file).as_path()), "read from the Sim Racing folder");
    }

    app.win.set_page("analyse".into());
    draw("rust_0_graphs_map");
    assert!(st.get_title().contains(stem), "title {}", st.get_title());
    let want_head = strip_tags(o["heading"].as_str().unwrap());
    assert_eq!(st.get_heading().to_string(), want_head);

    let orow = o["rows"].as_array().unwrap();
    assert!(orow.len() >= 8, "a three-lap race of five cars has laps: {}", orow.len());
    assert_eq!(st.get_rows().row_count(), orow.len(), "lap rows");
    for (i, wr) in orow.iter().enumerate() {
        let r = st.get_rows().row_data(i).unwrap();
        let what = format!("row {i}");
        assert_eq!(r.name.as_str(), wr["driver"].as_str().unwrap(), "{what} driver");
        assert_eq!(r.num.as_str(), wr["lap"].as_str().unwrap(), "{what} lap");
        assert_eq!(r.time.as_str(), wr["time"].as_str().unwrap(), "{what} time");
        assert_eq!(r.checked, wr["checked"].as_bool().unwrap(), "{what} ticked");
        assert_eq!(r.hidden, wr["hidden"].as_bool().unwrap(), "{what} hidden");
    }
    assert_eq!(st.get_show_ai(), o["show_ai"].as_bool().unwrap());
    assert_eq!(st.get_show_unf(), o["show_unf"].as_bool().unwrap());
    assert_eq!((0..st.get_rows().row_count()).filter(|i| st.get_rows().row_data(*i).unwrap().checked).count(), 2, "opens on two laps");
    let you: Vec<&Value> = orow.iter().filter(|r| r["driver"].as_str() == Some("You")).collect();
    assert!(you.len() >= 2 && you.iter().any(|r| r["time"].as_str().unwrap().contains(':')), "the player's laps: {you:?}");

    assert!(st.get_graphs().paths.row_count() >= 6, "graphs: {} paths", st.get_graphs().paths.row_count());
    assert!(st.get_map_small().paths.row_count() >= 3, "small map: {} paths", st.get_map_small().paths.row_count());

    let busy = |rgb: &[u8], what: &str| {
        let (colours, share) = shot::busyness(rgb);
        assert!(colours > 12 && share > 0.02, "{what} looks blank: {colours} colours, {share:.3} drawn");
    };
    st.set_tab(1);
    busy(&draw("rust_1_track_map"), "track map");
    assert!(st.get_map_full().paths.row_count() >= 3, "track map: {} paths", st.get_map_full().paths.row_count());
    st.set_tab(2);
    busy(&draw("rust_2_traction_circle"), "traction circle");
    assert!(st.get_traction().paths.row_count() >= 2, "traction circle: {} paths", st.get_traction().paths.row_count());

    st.set_tab(3);
    draw("rust_3_split_times");
    let otimes = o["times"].as_array().unwrap();
    let times = st.get_times();
    assert_eq!(times.row_count(), otimes.len(), "split-time rows");
    for (i, wr) in otimes.iter().enumerate() {
        let r = times.row_data(i).unwrap();
        let got: Vec<String> = (0..r.row_count()).map(|c| r.row_data(c).unwrap().text.to_string()).collect();
        let want: Vec<String> = wr.as_array().unwrap().iter().map(|c| c.as_str().unwrap().to_string()).collect();
        assert_eq!(got, want, "split row {i}");
    }

    st.set_tab(4);
    for (k, name) in ["Session summary", "Lap chart", "Lap by lap", "Speed report"].iter().enumerate() {
        st.invoke_report_changed(k as i32);
        let want = html_to_text(o["reports"][name].as_str().unwrap());
        assert_eq!(st.get_report_text().to_string(), want, "report {name}");
        assert!(want.lines().count() >= 6, "report {name} has rows: {want}");
        draw(&format!("rust_4_reports_{k}"));
    }
    st.invoke_report_changed(0);

    st.set_tab(5);
    busy(&draw("rust_5_race_graphs"), "race graphs");
    let ncar = o["ncar"].as_u64().unwrap() as usize;
    assert!(st.get_race().paths.row_count() >= ncar, "race chart: a line per driver: {} paths", st.get_race().paths.row_count());

    app.state.borrow_mut().analysis.ui = None;
    app.win.set_page("replays".into());
    draw("rust_replays");
    let rs = app.win.global::<ReplayState>();
    assert!(rs.get_analyse_enabled());
    rs.invoke_selected(0);
    rs.invoke_analyse();
    assert_eq!(app.win.get_page(), "analyse", "log: {}", rs.get_log());
    assert!(app.state.borrow().analysis.ui.as_ref().is_some_and(|u| u.path == sim.join(file)));
    st.set_tab(0);
    busy(&draw("rust_0_after_button"), "graphs after the button");

    let _ = std::fs::remove_dir_all(&tmp);
}

fn frozen_player_lap_channels_are_rebuilt_from_the_path() {
    use racer_launcher::analyser::Replay;
    let here = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/oracle");
    let o: Value = serde_json::from_str(&std::fs::read_to_string(here.join("oracle_analyse_tabs.json")).unwrap()).unwrap();
    let raw = fixture_bytes(&here, o["file"].as_str().unwrap());
    let nl = raw.iter().position(|b| *b == b'\n').unwrap();
    let h: Value = serde_json::from_slice(&raw[..nl]).unwrap();
    let good = Replay::from_parts(&h, &raw[nl + 1..]).unwrap();
    let ncar = h["ncar"].as_u64().unwrap() as usize;
    let tp: Vec<&str> = h["tele_player"].as_array().unwrap().iter().map(|v| v.as_str().unwrap()).collect();
    let fr = 1 + 4 * ncar + tp.len() + h["tele_ai"].as_array().unwrap().len() * (ncar - 1);
    let mut body = raw[nl + 1..].to_vec();
    let (jl, jd) = (1 + 4 * ncar + tp.iter().position(|n| *n == "lap").unwrap(), 1 + 4 * ncar + tp.iter().position(|n| *n == "lapdist").unwrap());
    for k in 0..body.len() / (4 * fr) {
        body[4 * (k * fr + jl)..4 * (k * fr + jl) + 4].copy_from_slice(&0.0f32.to_le_bytes());
        body[4 * (k * fr + jd)..4 * (k * fr + jd) + 4].copy_from_slice(&0.0034f32.to_le_bytes());
    }
    let mine = |r: &Replay| r.laps.iter().chain(&r.unfinished).filter(|l| l.car == 0).map(|l| (l.num, l.time.unwrap_or(-l.reached))).collect::<Vec<_>>();
    let want = mine(&good);
    assert!(want.len() >= 2 && want.iter().any(|w| w.1 > 0.0), "the fixture has the player's laps: {want:?}");
    unsafe { std::env::set_var("RACER_ANALYSE_LAPFIX", "0") };
    let frozen = Replay::from_parts(&h, &body).unwrap();
    unsafe { std::env::remove_var("RACER_ANALYSE_LAPFIX") };
    assert!(mine(&frozen).iter().all(|l| l.1 <= 0.0), "frozen, as recorded: no timed lap of the player's {:?}", mine(&frozen));
    let got = mine(&Replay::from_parts(&h, &body).unwrap());
    assert_eq!(got.len(), want.len(), "player laps {got:?} vs {want:?}");
    for (g, w) in got.iter().zip(&want) {
        assert_eq!(g.0, w.0);
        let tol = if w.1 > 0.0 { 0.1 } else { 15.0 };
        assert!((g.1 - w.1).abs() < tol, "lap {}: {:.3} rebuilt vs {:.3} recorded (negative: metres reached)", w.0, g.1, w.1);
    }
}
