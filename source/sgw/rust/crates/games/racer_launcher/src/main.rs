// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
#![cfg_attr(windows, windows_subsystem = "windows")]
use std::collections::BTreeMap;
use std::path::PathBuf;
use std::rc::Rc;

use racer_launcher::garage::{Choice, Garage, GarageData, GarageMath, RacerMath};
use racer_launcher::model::{Drive, World};
use racer_launcher::qsettings::{Store, conf_path};
use racer_launcher::search::{RealClassic, Roots};
use racer_launcher::ui::App;
use slint::ComponentHandle;

fn here_data_dir(here: &std::path::Path) -> PathBuf {
    here.join("../../data/juliaracer")
}

fn game_here(base: &BTreeMap<String, String>) -> PathBuf {
    if racer_launcher::launch::julia_engine(base) {
        return base.get("RACER_GAME_DIR").map(PathBuf::from).unwrap_or_else(|| std::env::current_dir().unwrap());
    }
    base.get("SGW_ROOT").map(|r| PathBuf::from(r).join("SAT/jrpkg/juliaRacer/demo/native")).filter(|d| d.is_dir()).unwrap_or_else(|| std::env::current_dir().unwrap())
}

fn today() -> String {
    let secs = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0) as i64;
    let (y, m, d) = civil(secs.div_euclid(86400));
    format!("{y:04}-{m:02}-{d:02}")
}
fn civil(z: i64) -> (i64, i64, i64) {
    let z = z + 719468;
    let era = z.div_euclid(146097);
    let doe = z.rem_euclid(146097);
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    (yoe + era * 400 + i64::from(m <= 2), m, d)
}

fn main() {
    iq_common::platform::init();
    let mut args: Vec<String> = std::env::args().collect();
    iq_common::logs::take_verbose_flag(&mut args);
    if let Some(secs) = racer_launcher::probe::secs_arg(&args) {
        let r = racer_launcher::probe::run(std::path::Path::new("/dev/input"), std::path::Path::new(racer_launcher::evdev::BY_ID_DIR), secs, &mut std::io::stdout().lock());
        std::process::exit(if r.is_ok() { 0 } else { 1 });
    }
    iq_common::logs::start("racing");
    let smoke = std::env::var("SGW_SMOKE").map(|v| v == "1").unwrap_or(false);
    if smoke && std::env::var_os("SIM_RACING_DIR").is_none() {
        let d = std::env::temp_dir().join(format!("sim-racing-smoke-{}", std::process::id()));
        unsafe { std::env::set_var("SIM_RACING_DIR", &d); }
    }
    let smoke_win = smoke.then(|| racer_launcher::shot::install(1100, 760));
    let base: BTreeMap<String, String> = std::env::vars().collect();
    let here = game_here(&base);
    let (garage_dir, radial_toml) = racer_launcher::paths::garage_tables(&base, &here);
    let mut world = World { radial: radial_toml.is_file(), ..World::default() };
    world.gfx_julia = base.get("RACER_GFX_JULIA").is_some_and(|v| v == "1");
    let garage_data = GarageData::load(&garage_dir).map(Rc::new);
    let math: Rc<dyn GarageMath> = Rc::new(RacerMath::shipped());
    let data_root = racer_launcher::paths::classic_data_root(&base, &here);
    if let (Ok(data), Some(root)) = (&garage_data, data_root) {
        let roots = Roots {
            setups: std::env::var_os("JM_CLASSIC_SETUPS_ROOT").map(PathBuf::from).unwrap_or_else(|| root.join("gamesetups")),
            gamedata: std::env::var_os("JR_CLASSIC").map(PathBuf::from).unwrap_or_else(|| root.join("gamedata")),
        };
        if let Some(c) = racer_launcher::carset55::cars55(&roots.gamedata) { world.has55 = true; world.cars55 = c; }
        world.real = Some(RealClassic { roots, data: data.clone(), math: math.clone() });
    }
    world.refresh_saved();
    let cp = conf_path();
    let mut drive = Drive::load(Store::load(&cp), &world);
    drive.apply_plan(&base.get("SGW_PLAN").cloned().unwrap_or_default());
    let spawn: racer_launcher::ui::Spawn = Box::new(|spec| {
        std::process::Command::new(&spec.program)
            .args(&spec.args)
            .env_clear()
            .envs(&spec.env)
            .current_dir(&spec.cwd)
            .spawn()
            .map(Some)
            .map_err(|e| e.to_string())
    });
    let cal_home = if racer_launcher::launch::julia_engine(&base) { here.clone() } else { racer_launcher::paths::cal_dir(&base).unwrap_or_else(|| here.clone()) };
    let app = App::new(drive, world, base, here.clone(), Some(cp), spawn);
    iq_ui::app_id();
    match garage_data {
        Ok(data) => app.attach_garage(Garage::new(data, math, Choice { base: "default".into(), named: None, name: None })),
        Err(e) => eprintln!("garage unavailable: {e}"),
    }
    app.attach_replays_also(&here_data_dir(&here), vec![racer_launcher::paths::sim_racing_dir_proc()]);
    let default_match = std::env::var("JR_DEFAULT_PROFILE_MATCH").unwrap_or_default();
    let _ = std::fs::create_dir_all(&cal_home);
    let cfg = |d: &str| cal_home.join(d);
    app.attach_calibration(racer_launcher::calib::CalPaths { conf: cfg("joystick.conf"), profile_dir: cfg("joystick_profiles"), builtin_dir: cfg("controller_profiles") }, &default_match, &today());
    let preferred = racer_launcher::calib::load_meta(&cal_home.join("joystick.conf")).get("device").cloned().unwrap_or_default();
    app.state.borrow_mut().pad.source = Box::new(iq_pad::dev::default_sources());
    app.state.borrow_mut().pad.set_guest(std::env::var("SGW_CHILD").is_ok_and(|v| !v.is_empty()));
    let _joy_timer = app.start_joy_reader(racer_launcher::evdev::Reader::new(std::path::Path::new("/dev/input"), &preferred));
    if let Some(win) = smoke_win {
        app.win.show().unwrap();
        let t0 = std::time::Instant::now();
        while t0.elapsed() < std::time::Duration::from_secs(2) {
            racer_launcher::shot::render(&win, 1100, 760);
            std::thread::sleep(std::time::Duration::from_millis(100));
        }
        eprintln!("racer_launcher: smoke ok");
        std::process::exit(0);
    }
    app.win.run().unwrap();
    app.state.borrow_mut().stop_head_tracker();
}
