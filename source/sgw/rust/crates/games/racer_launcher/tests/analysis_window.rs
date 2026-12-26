// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use std::collections::BTreeMap;

use racer_launcher::analyse_ui::*;
use racer_launcher::model::{Drive, World};
use racer_launcher::qsettings::Store;
use racer_launcher::shot;
use racer_launcher::ui::{AnalyseState, App, EngineState, ReplayState};
use slint::{ComponentHandle, Model};

fn write_ppm(path: &str, w: u32, h: u32, rgb: &[u8]) {
    let mut v = format!("P6\n{w} {h}\n255\n").into_bytes();
    v.extend_from_slice(rgb);
    std::fs::write(path, v).unwrap();
}

#[test]
fn analyse_and_engine_pages_draw_and_respond() {
    let Ok(rec) = std::env::var("RACER_ORACLE_REC") else {
        eprintln!("analysis window test SKIPPED: set RACER_ORACLE_REC to a folder of recordings");
        return;
    };
    let (w, h) = (1280u32, 820u32);
    let tmp = std::env::temp_dir().join(format!("racer_analyse_ui_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&tmp);
    std::fs::create_dir_all(&tmp).unwrap();
    unsafe {
        std::env::set_var("HOME", &tmp); std::env::set_var("XDG_CONFIG_HOME", &tmp);
        std::env::set_var("SIM_RACING_DIR", tmp.join("sr"));
    }
    let name = "replay_watglen 8ai 2026-11-24 20-24-53";
    let rdir = tmp.join("replays");
    std::fs::create_dir_all(&rdir).unwrap();
    std::fs::copy(std::path::Path::new(&rec).join(format!("{name}.jrt")), rdir.join(format!("{name}.jrt"))).unwrap();
    std::fs::write(rdir.join(format!("{name}.jmr")), b"").unwrap();

    let win = shot::install(w, h);
    let wd = World::default();
    let d = Drive::load(Store::default(), &wd);
    let app = App::new(d, wd, BTreeMap::from([("RACER_ENGINE".to_string(), "julia".to_string())]), std::env::temp_dir(), None, Box::new(|_| Ok(None)));
    app.state.borrow_mut().analysis.labels = BTreeMap::from([("55s6".to_string(), "Mercedes-Benz W196".to_string()), ("55s0".to_string(), "Vanwall VW55".to_string())]);
    app.attach_replays(&rdir);
    if let Ok(data) = racer_launcher::garage::GarageData::load(std::path::Path::new("/home/user/sgw/SAT/jrpkg/juliaRacer/JuliaMotorMTK/src")) {
        use racer_launcher::garage::{Choice, Garage, RacerMath};
        app.attach_garage(Garage::new(std::rc::Rc::new(data), std::rc::Rc::new(RacerMath::shipped()), Choice { base: "default".into(), named: None, name: None }));
    }
    app.win.show().unwrap();
    let shots = std::env::var("RACER_SHOT_DIR").ok();
    let draw = |label: &str| -> Vec<u8> {
        let mut rgb = vec![];
        for _ in 0..8 {
            rgb = shot::render(&win, w, h);
            std::thread::sleep(std::time::Duration::from_millis(60));
        }
        let (colours, share) = shot::busyness(&rgb);
        assert!(colours > 12 && share > 0.02, "{label} looks blank: {colours} colours, {share:.3} drawn");
        if let Some(d) = &shots {
            write_ppm(&format!("{d}/analyse_{label}.ppm"), w, h, &rgb);
        }
        rgb
    };

    let rs = app.win.global::<ReplayState>();
    rs.invoke_selected(0);
    rs.invoke_analyse();
    assert_eq!(app.win.get_page(), "analyse");
    let st = app.win.global::<AnalyseState>();
    assert!(st.get_title().contains("watglen"), "title {}", st.get_title());
    assert!(st.get_rows().row_count() > 10);
    let ticked = |st: &AnalyseState| (0..st.get_rows().row_count()).filter(|i| st.get_rows().row_data(*i).unwrap().checked).count();
    assert_eq!(ticked(&st), 2, "the window opens on a comparison of two laps");

    let first = draw("0_graphs_map");
    assert!(st.get_graphs().paths.row_count() >= 6, "graphs drawn: {} paths", st.get_graphs().paths.row_count());
    assert!(st.get_map_small().paths.row_count() >= 3);
    let before = st.get_graphs().labels.row_count();
    st.invoke_graphs_pointer(0, 400.0, 100.0, false);
    assert!(st.get_graphs().labels.row_count() > before, "read-outs at the cursor");
    let lab = |st: &AnalyseState| (0..st.get_graphs().labels.row_count()).map(|i| st.get_graphs().labels.row_data(i).unwrap().t.to_string()).collect::<Vec<_>>();
    let l0 = lab(&st);
    st.invoke_graphs_scrolled(400.0, 100.0, 120.0);
    assert_ne!(lab(&st), l0, "the wheel zoomed");
    st.invoke_graphs_reset();
    let free = |st: &AnalyseState| (0..st.get_rows().row_count()).filter(|i| { let r = st.get_rows().row_data(*i).unwrap(); !r.checked && !r.hidden }).collect::<Vec<_>>();
    st.invoke_tick(free(&st)[0] as i32, true);
    assert_eq!(ticked(&st), 3);
    st.invoke_chan(2, false);
    st.invoke_graphs_pointer(0, 300.0, 100.0, false);
    draw("0_graphs_map_three");
    for _ in 0..4 {
        if let Some(i) = free(&st).first() {
            st.invoke_tick(*i as i32, true);
        }
    }
    assert_eq!(ticked(&st), 5, "at most five laps");

    for (tab, label) in [(1, "1_track_map"), (2, "2_traction"), (3, "3_times"), (4, "4_reports"), (5, "5_race_chart")] {
        st.set_tab(tab);
        let pic = draw(label);
        assert_ne!(pic, first, "tab {tab} replaced the first");
    }
    assert!(st.get_race().paths.row_count() >= 9, "the race chart has a line per driver: {}", st.get_race().paths.row_count());
    let names: Vec<String> = (0..st.get_race().labels.row_count()).map(|i| st.get_race().labels.row_data(i).unwrap().t.to_string()).collect();
    assert!(names.iter().any(|n| n.contains("Mercedes-Benz W196")), "car names: {names:?}");
    st.invoke_race_mode_changed(1);
    draw("5_race_history");
    st.invoke_race_mode_changed(2);
    draw("5_lap_chart");
    st.set_tab(4);
    st.invoke_report_changed(1);
    assert!(st.get_report_text().contains("Lap"), "{}", st.get_report_text());
    st.set_tab(1);
    st.invoke_speed_changed(true);
    draw("1_track_map_speed");
    st.invoke_speed_changed(false);
    st.invoke_anim_seek(400);
    assert!(st.get_anim_label() != "0:00.0" && st.get_anim_label().contains(':'), "{}", st.get_anim_label());
    draw("1_track_map_animated");
    let p0 = st.get_map_full().paths.row_data(0).unwrap().d.to_string();
    st.invoke_map_full_pointer(1, 100.0, 100.0, true);
    st.invoke_map_full_pointer(0, 160.0, 130.0, true);
    st.invoke_map_full_pointer(2, 160.0, 130.0, false);
    assert_ne!(st.get_map_full().paths.row_data(0).unwrap().d.to_string(), p0, "the map panned");
    st.invoke_map_full_reset();
    assert_eq!(st.get_map_full().paths.row_data(0).unwrap().d.to_string(), p0, "double-click resets");

    app.win.set_page("engine".into());
    let rgb = draw("6_engine");
    let (colours, _) = shot::busyness(&rgb);
    assert!(colours > 12);
    let es = app.win.global::<EngineState>();
    if app.state.borrow().garage.is_some() {
        assert!(es.get_scene().paths.row_count() >= 5, "the curves are drawn");
        assert!(es.get_title().contains("Lotus"));
    }
    let _ = std::fs::remove_dir_all(&tmp);
}
