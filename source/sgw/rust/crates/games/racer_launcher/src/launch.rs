// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use crate::model::{Drive, HUD_FLAGS, MIRROR_DETAIL, MSAA_VALUES, PLAYER_CARS, TRACK_KEYS, World};

pub const TELEMETRY_PORT: u16 = 49650;

#[derive(Clone, Debug, PartialEq)]
pub struct LaunchSpec {
    pub program: String,
    pub args: Vec<String>,
    pub cwd: PathBuf,
    pub env: BTreeMap<String, String>,
}

pub fn find_julia(base_env: &BTreeMap<String, String>) -> String {
    if let Some(path) = base_env.get("PATH") {
        for dir in path.split(':').filter(|d| !d.is_empty()) {
            let p = Path::new(dir).join("julia");
            if is_exec_file(&p) {
                return p.to_string_lossy().into_owned();
            }
        }
    }
    if let Some(home) = base_env.get("HOME") {
        let c = Path::new(home).join(".juliaup/bin/julia");
        if c.exists() {
            return c.to_string_lossy().into_owned();
        }
    }
    "julia".into()
}

fn is_exec_file(p: &Path) -> bool {
    iq_common::platform::is_executable(p)
}

impl Drive {
    pub fn launch(&mut self, w: &World, base_env: &BTreeMap<String, String>, here: &Path) -> Result<LaunchSpec, String> {
        if self.net_mode == 2 && self.net_host.trim().is_empty() {
            return Err("Enter the host's address (shown on the host's launcher).".into());
        }
        if self.track == crate::model::TRACK_MAX {
            return Err("Rouen is in the Sim Racing only (the Julia game has no Rouen track): start it with the Sim Racing engine.".into());
        }
        self.store.set("session/track", self.track);
        self.store.set("session/mode", self.mode);
        self.store.set("session/laps", self.laps);
        self.ai_save(w);
        self.store.set_flag("session/qual", self.qual);
        self.store.set("car/gearbox", self.gearbox);

        let mut e = base_env.clone();
        let mut ins = |k: &str, v: String| {
            e.insert(k.to_string(), v);
        };
        ins("TRACK", TRACK_KEYS[self.track.min(crate::model::TRACK_MAX)].into());
        let is_race = self.mode == 1;
        ins("JM_MODE", if is_race { "race" } else { "practice" }.into());
        ins("JM_LAPS", self.laps.to_string());
        ins("JM_AI", (if is_race || self.track != 1 { self.ai } else { 0 }).to_string());
        ins("JM_AI_PCT", self.ai_pct.to_string());
        let player = if self.player.is_empty() { "lotus".to_string() } else { self.player.clone() };
        ins("JM_PLAYER_CAR", player.clone());
        let cs = self.car_set(w);
        if cs != "67" {
            ins("JM_CARSET", cs.clone());
        }
        if let Some(wet) = self.launch_env_wetness(w) {
            ins("JM_WETNESS", wet.into());
        }
        ins("JM_AI_STYLE", self.ai_style.clone());
        if self.ai_style == "racecraft" {
            ins("JM_RAI_AGGRESSION", format!("{:.2}", self.aggr));
        }
        ins("JM_INC_LIMIT", self.inclim.to_string());
        ins("JM_INC_MAX", self.incmax.to_string());
        ins("ZAND_SHIFT", if self.gearbox == 0 { "auto" } else { "manual" }.into());
        let (base, _) = self.setup_choice(w);
        ins("JM_CARSETUP", base);
        if let Some(gf) = w.garage_file.as_ref().filter(|g| !g.is_empty()) {
            ins("JM_GARAGE", gf.clone());
        }
        ins("JM_FUEL", ["event", "full"][self.fuel].into());
        let xp = self.crossply_on(w);
        ins("JM_TYRE", if xp { "crossply" } else { "radial" }.into());
        if xp {
            let tk = TRACK_KEYS[self.track.min(crate::model::TRACK_MAX)];
            let import = |p: Option<String>| p.and_then(|p| w.import_garage(&p, true));
            if cs == "67" {
                if let Some(g) = import(w.crossply_setup_for("lotus", tk)) {
                    ins("JM_AI_GARAGE", g);
                }
            }
            let cars: Vec<String> = if cs == "67" { PLAYER_CARS.iter().map(|c| c.1.to_string()).collect() } else { w.cars55.iter().map(|c| c.1.clone()).collect() };
            let aig: Vec<String> = cars.iter().filter_map(|c| import(w.crossply_setup_for(c, tk)).map(|g| format!("{c}={g}"))).collect();
            if !aig.is_empty() {
                ins("JM_AI_GARAGES", aig.join(";"));
            }
        }
        if !base_env.contains_key("JM_TIMING") {
            ins("JM_TIMING", "1".into());
        }
        if self.mute {
            ins("JM_NOSOUND", "1".into());
        }
        if self.noffb {
            ins("JM_NOFFB", "1".into());
        }
        if !self.drivelog {
            ins("JM_NODRIVELOG", "1".into());
        }
        if !self.replay {
            ins("JM_NOREPLAY", "1".into());
        }
        if self.qual {
            ins("JM_QUAL", "1".into());
        }
        if self.d2 {
            ins("JM_2D", "1".into());
        }
        self.store.set("net/mode", self.net_mode);
        self.store.set("net/port", self.net_port);
        self.store.set("net/host", self.net_host.trim());
        if self.net_mode != 0 {
            ins("JM_NET_PORT", self.net_port.to_string());
            if !self.net_pw.trim().is_empty() {
                ins("JM_NET_PASSWORD", self.net_pw.trim().into());
            }
            if let Some(n) = self.plan.as_ref().and_then(|p| p.name.clone()) {
                ins("SGW_NAME", n);
            }
            if self.net_mode == 1 {
                ins("JM_NET", "host".into());
                if self.stalls != 0 {
                    ins("JM_NET_STALLS", self.stalls.to_string());
                }
            } else {
                ins("JM_NET", "join".into());
                ins("JM_NET_HOST", self.net_host.trim().into());
            }
        }
        if self.telemetry {
            ins("JM_TELEMETRY", "1".into());
            ins("JM_TELEMETRY_PORT", TELEMETRY_PORT.to_string());
        }
        let res = w.res_values().get(self.res).cloned().unwrap_or_default();
        let msaa = MSAA_VALUES[self.msaa.min(3)];
        self.gfx_save(w);
        self.store.set_flag("gfx/full", self.full);
        ins("JM_RES", res);
        ins("JM_MSAA", msaa.into());
        if self.full {
            ins("JM_FULLSCREEN", "1".into());
        }
        self.store.set_flag("hud/segnames", self.segnames);
        if self.head_tracker { self.store.set_flag("hud/headtracker", true); } else { self.store.remove("hud/headtracker"); }
        if self.head_sens == 100 { self.store.remove("hud/headsens"); } else { self.store.set("hud/headsens", self.head_sens.clamp(50, 200)); }
        if self.show_fps { self.store.set_flag("hud/showfps", true); } else { self.store.remove("hud/showfps"); }
        if !self.segnames {
            ins("JM_SEGNAME_SECS", "0".into());
        }
        for (i, (k, var)) in HUD_FLAGS.iter().enumerate() {
            self.store.set_flag(k, self.hud[i]);
            if !self.hud[i] {
                ins(var, "0".into());
            }
        }
        self.store.set_flag("scene/spectators", self.spect);
        if self.spect {
            ins("JM_SAFE_SPECTATORS", "1".into());
        }
        if self.net_mode == 0 {
            ins("JM_WARM_HOLD", "1".into());
        }
        let mut args: Vec<String> = ["-t", "2", "--gcthreads=3,1", "--project=."].iter().map(|s| s.to_string()).collect();
        let sysimg = here.join("jlracer.so");
        if sysimg.exists() {
            args.push("-J".into());
            args.push(sysimg.to_string_lossy().into_owned());
        }
        args.push("drive_native_mtk.jl".into());
        Ok(LaunchSpec { program: find_julia(base_env), args, cwd: here.to_path_buf(), env: e })
    }

    fn ai_save(&mut self, w: &World) {
        if self.car_set(w) == "55" && self.ai55_own_on() {
            self.store.set("session/ai55", self.ai);
            let v = self.ai_count_67();
            self.store.set("session/ai", v);
        } else {
            self.store.set("session/ai", self.ai);
        }
    }
}

pub const RUST_TRACKS: [Option<&str>; 7] = [Some("zandvort"), Some("skidpad"), Some("nurburg"), Some("watglen"), Some("monza"), Some("spa67"), Some("rouen")];
const RUST_CARS: [(&str, &str); 7] = [("lotus", "Lotus"), ("eagle", "Eagle"), ("ferrari", "Ferrari"), ("brabham", "Brabham"), ("cooper", "Cooper"), ("honda", "Honda"), ("brm", "BRM")];

fn rust_car55(key: &str) -> &'static str {
    const K: [&str; 9] = ["55s0", "55s1", "55s2", "55s3", "55s4", "55s5", "55s6", "55s7", "55s8"];
    K.iter().find(|k| k.eq_ignore_ascii_case(key)).copied().unwrap_or(K[0])
}

pub fn julia_engine(base_env: &BTreeMap<String, String>) -> bool {
    base_env.get("RACER_ENGINE").map(|v| v.eq_ignore_ascii_case("julia")).unwrap_or(false)
}

impl Drive {
    pub fn launch_env_wetness(&self, w: &World) -> Option<&'static str> { if w.radial && self.wet != 0 { Some("4") } else { None } }
    pub fn rust_unsupported(&self, w: &World) -> Vec<&'static str> {
        let mut v = vec![];
        if self.fuel != 0 { v.push("Fuel load"); }
        if self.car_set(w) == "55" {
            if w.garage_file.as_ref().is_some_and(|g| !g.is_empty()) || self.setup_key.as_deref().is_some_and(|k| k != "default") { v.push("Car setups (garage) for the 1955 cars"); }
        } else if self.tyre != "radial" || self.crossply_on(w) { v.push("Tyre choice and car setups (garage)"); }
        if self.d2 { v.push("2D view"); }
        if !self.segnames || self.hud.iter().any(|h| !h) { v.push("HUD readouts and segment names"); }
        if self.spect { v.push("Safe spectators"); }
        v
    }

    pub fn launch_engine(&mut self, w: &World, base_env: &BTreeMap<String, String>, here: &Path, exe_dir: Option<&Path>) -> Result<LaunchSpec, String> {
        if julia_engine(base_env) { self.launch(w, base_env, here) } else { self.launch_rust(w, base_env, exe_dir) }
    }

    pub fn launch_engine_seats(&mut self, w: &World, base_env: &BTreeMap<String, String>, here: &Path, exe_dir: Option<&Path>) -> Result<Vec<LaunchSpec>, String> {
        if self.player_blocker().is_none() {
            self.remember_colours();
        }
        let local = self.plan.as_ref().map(|p| p.local.clone()).unwrap_or_default();
        if julia_engine(base_env) || local.len() < 2 {
            return self.launch_engine(w, base_env, here, exe_dir).map(|s| vec![s]);
        }
        self.launch_seats_rust(w, base_env, exe_dir, &local)
    }

    pub fn launch_seats_rust(&mut self, w: &World, base_env: &BTreeMap<String, String>, exe_dir: Option<&Path>, local: &[crate::model::LocalSeat]) -> Result<Vec<LaunchSpec>, String> {
        let saved = (self.net_mode, self.net_pw.clone());
        let on_this_computer = self.net_mode == 0;
        if on_this_computer {
            self.net_mode = 1;
            if self.net_pw.trim().is_empty() {
                let t = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_nanos()).unwrap_or(0);
                self.net_pw = format!("couch{:x}", t ^ ((std::process::id() as u128) << 40));
            }
        }
        let join_to = if saved.0 == 2 { format!("{}:{}", self.net_host.trim(), self.net_port) } else { format!("127.0.0.1:{}", self.net_port) };
        let base = self.launch_rust(w, base_env, exe_dir);
        self.net_mode = saved.0;
        self.net_pw = saved.1;
        let base = base?;
        let names: Vec<String> = local.iter().map(|s| s.name.trim().to_string()).collect();
        let sim_dir = crate::paths::sim_racing_dir(base_env);
        let copies: Vec<(i64, i64)> = local.iter().enumerate().skip(1).map(|(k, s)| (k as i64, s.monitor.max(0))).collect();
        let places = iq_sgwplay::windows_here::tiles_for(local.first().map_or(0, |s| s.monitor.max(0)), &copies);
        Ok(local.iter().enumerate().map(|(k, seat)| {
            let mut spec = base.clone();
            let mut args = std::mem::take(&mut spec.args);
            args.retain(|a| a != "--fullscreen");
            spec.env.remove("JM_FULLSCREEN");
            let place = if k == 0 { iq_sgwplay::windows_here::main_tile(&places) } else { places.iter().find(|(w, _)| *w == Some(k as i64)).map(|(_, t)| *t) };
            if let Some((key, v)) = place.map(|t| t.to_env()) {
                spec.env.insert(key, v);
            }
            strip_opt(&mut args, "--name");
            if on_this_computer {
                strip_opt(&mut args, "--seat-names");
                args.extend(["--seat-names".into(), names.join(",")]);
                strip_opt(&mut args, "--seat-colours");
                args.extend(["--seat-colours".into(), local.iter().map(|s| s.colour.clone()).collect::<Vec<_>>().join(",")]);
            }
            if k > 0 {
                strip_opt(&mut args, "--car");
                args.extend(["--car".into(), Self::racer_car(self.car_set(w) == "55", &self.seat_car(w, k)).into()]);
                strip_net(&mut args);
                args.extend(["--join".into(), join_to.clone()]);
                spec.env.remove("JM_TELEMETRY");
            }
            args.extend(["--name".into(), names[k].clone(), "--monitor".into(), seat.monitor.max(0).to_string(), "--seat".into(), (k + 1).to_string()]);
            if !seat.device.is_empty() && seat.device != iq_sgwplay::seats::KEYBOARD {
                args.extend(["--device".into(), seat.device.clone()]);
            }
            if let Some(d) = &sim_dir {
                args.extend(["--seat-dir".into(), d.join(format!("seat{}", k + 1)).to_string_lossy().into_owned()]);
            }
            for (key, v) in iq_sgwplay::sound::env_for(&seat.sound) {
                spec.env.insert(key, v);
            }
            spec.env.insert("SGW_NAME".into(), names[k].clone());
            if !seat.colour.is_empty() { strip_opt(&mut args, "--colour"); args.extend(["--colour".into(), seat.colour.clone()]); spec.env.insert("SGW_COLOUR".into(), seat.colour.clone()); }
            spec.args = args;
            spec
        }).collect())
    }

    pub fn msaa_value(&self) -> &'static str { MSAA_VALUES[self.msaa.min(MSAA_VALUES.len() - 1)] }

    pub fn window_args(&self, w: &World) -> Vec<String> {
        let mut a = Vec::new();
        let res = w.res_values().get(self.res).cloned().unwrap_or_default();
        if res.contains('x') { a.push("--size".into()); a.push(res); }
        if self.full { a.push("--fullscreen".into()); }
        if self.show_fps { a.push("--show-fps".into()); }
        a.extend(["--msaa".into(), self.msaa_value().into()]);
        a.extend(["--mirror-detail".into(), MIRROR_DETAIL[self.mirror_detail.min(2)].into()]);
        if self.head_tracker { a.extend(["--head-tracker".into(), "--head-sens".into(), format!("{:.2}", self.head_sens.clamp(50, 200) as f32 / 100.0)]); }
        a
    }

    fn racer_car(set55: bool, key: &str) -> &'static str {
        let key = if key.is_empty() { "lotus" } else { key };
        if set55 { rust_car55(key) } else { RUST_CARS.iter().find(|c| c.0 == key).map(|c| c.1).unwrap_or("Lotus") }
    }

    pub fn launch_rust(&mut self, w: &World, base_env: &BTreeMap<String, String>, exe_dir: Option<&Path>) -> Result<LaunchSpec, String> {
        if self.net_mode == 2 && self.net_host.trim().is_empty() {
            return Err("Enter the host's address (shown on the host's launcher).".into());
        }
        if let Some(why) = self.player_blocker() { return Err(why); }
        let Some(track) = RUST_TRACKS[self.track.min(crate::model::TRACK_MAX)] else {
            return Err("That track is not in the Rust Sim Racing (choose another track, or set RACER_ENGINE=julia).".into());
        };
        let skidpad = track == "skidpad";
        if track == "rouen" && base_env.get("SIM_RACING_ROUEN").map(|v| v.as_str()) != Some("1") {
            return Err("Rouen is not offered yet: its fences and trackside obstacles are not built from the game data (choose another track).".into());
        }
        let set55 = self.car_set(w) == "55";
        let p = crate::paths::resolve(base_env)?;
        let bin = crate::paths::find_racer(base_env, exe_dir).ok_or("The racer program was not found (SGW_RACER_BIN, next to the launcher, SGW_ROOT/rust/target/release, or PATH).")?;
        if self.net_mode != 2 || self.host_race.is_none() {
            self.store.set("session/track", self.track);
            self.store.set("session/mode", self.mode);
            self.store.set("session/laps", self.laps);
            self.ai_save(w);
            self.store.set_flag("session/qual", self.qual);
        }
        self.store.set("car/gearbox", self.gearbox);
        let car = Self::racer_car(set55, &self.player);
        let _ = std::fs::create_dir_all(&p.cal);
        let mut args: Vec<String> = vec![
            "--data".into(), p.data.to_string_lossy().into_owned(),
            "--track".into(), track.into(),
            "--laps".into(), self.laps.max(1).to_string(),
            "--ai".into(), if skidpad { "0".into() } else { self.ai.clamp(0, if set55 { 8 } else { 6 }).to_string() },
        ];
        if set55 { args.extend(["--set".into(), "55".into(), "--tyre".into(), if self.crossply_on(w) { "crossply" } else { "radial" }.into()]); }
        args.extend(["--car".into(), car.into(), "--cal".into(), crate::paths::cal_for_racer(base_env, &p.cal).to_string_lossy().into_owned()]);
        let res = w.res_values().get(self.res).cloned().unwrap_or_default();
        if res.contains('x') {
            args.push("--size".into());
            args.push(res);
        }
        let race = self.mode == 1 && !skidpad;
        args.extend(["--mode".into(), if race { "race" } else { "practice" }.into()]);
        if race && self.qual { args.push("--qual".into()); }
        args.extend(["--ai-pct".into(), self.ai_pct.to_string()]);
        if self.wet != 0 && w.radial && !skidpad { args.extend(["--wet".into(), "4".into()]); }
        args.extend(["--ai-style".into(), if self.ai_style == "racecraft" { "full" } else { "simple" }.into()]);
        if self.ai_style == "racecraft" { args.extend(["--ai-aggr".into(), format!("{:.2}", self.aggr)]); }
        args.extend(["--inc-limit".into(), self.inclim.to_string(), "--inc-max".into(), self.incmax.to_string()]);
        args.extend(["--pit-repairs".into(), self.pit_repairs_word().into()]);
        if self.mute { args.extend(["--sound".into(), "off".into()]); }
        if self.noffb { args.extend(["--ffb".into(), "off".into()]); }
        if !self.drivelog { args.push("--no-drive-log".into()); }
        if !self.replay { args.push("--no-replay".into()); }
        if self.full { args.push("--fullscreen".into()); }
        if self.show_fps { args.push("--show-fps".into()); }
        self.gfx_save(w);
        args.extend(["--msaa".into(), self.msaa_value().into()]);
        args.extend(["--mirror-detail".into(), MIRROR_DETAIL[self.mirror_detail.min(2)].into()]);
        if self.head_tracker { args.extend(["--head-tracker".into(), "--head-sens".into(), format!("{:.2}", self.head_sens.clamp(50, 200) as f32 / 100.0)]); }
        let mut e = base_env.clone();
        if self.net_mode != 0 {
            if self.net_mode == 1 {
                args.push("--host".into());
                args.push(self.net_port.to_string());
            } else {
                args.push(if self.net_watch { "--watch" } else { "--join" }.into());
                args.push(format!("{}:{}", self.net_host.trim(), self.net_port));
            }
            if self.net_mode == 1 && !self.watchers_ok { args.push("--no-watchers".into()); }
            if self.aids_off { args.push("--aids-off".into()); }
            if let Some(n) = self.plan.as_ref().and_then(|p| p.name.clone()) {
                args.push("--name".into());
                args.push(n.clone());
                e.insert("SGW_NAME".into(), n);
            }
            if let Some(p) = self.plan.as_ref().filter(|p| p.seat_names.iter().any(|n| !n.is_empty())) {
                args.push("--seat-names".into());
                args.push(p.seat_names.join(","));
            }
            if let Some(p) = self.plan.as_ref().filter(|p| p.seat_colours.iter().any(|n| !n.is_empty())) {
                args.push("--seat-colours".into());
                args.push(p.seat_colours.join(","));
            }
        }
        if let Some(p) = self.plan.as_ref() {
            if self.net_mode == 0 && !p.you_name.trim().is_empty() {
                args.push("--name".into());
                args.push(p.you_name.trim().into());
                e.insert("SGW_NAME".into(), p.you_name.trim().into());
            }
            if !p.you_colour.is_empty() {
                args.push("--colour".into());
                args.push(p.you_colour.clone());
                e.insert("SGW_COLOUR".into(), p.you_colour.clone());
            }
        }
        if self.net_mode != 0 {
            if !self.net_pw.trim().is_empty() {
                e.insert("JM_NET_PASSWORD".into(), self.net_pw.trim().into());
            }
            if self.net_mode == 2 && self.net_slot >= 2 {
                e.insert("JM_NET_ID".into(), self.net_slot.to_string());
            }
        }
        if let Some(d) = self.display.as_ref().filter(|_| self.net_mode != 0) {
            args.retain(|a| a != "--fullscreen");
            if d.full {
                args.push("--fullscreen".into());
                if let Some(m) = d.monitor { args.extend(["--monitor".into(), m.to_string()]); }
            }
            if let Some((w, h)) = d.size { args.extend(["--size".into(), format!("{w}x{h}")]); }
            if !d.view.is_empty() { e.insert("RACER_START_VIEW".into(), d.view.clone()); }
        }
        for (k, v) in [("RACER_DATA", &p.data), ("RACER_CAL_DIR", &crate::paths::cal_for_racer(base_env, &p.cal)), ("RACER_GLUE_DIR", &p.glue), ("RACER_FFB_TABLE", &p.ffb_table), ("RACER_BUILD_DATA", &p.build)] {
            e.insert(k.into(), v.to_string_lossy().into_owned());
        }
        e.insert("ZAND_SHIFT".into(), if self.gearbox == 0 { "auto" } else { "manual" }.into());
        if let Some(d) = crate::paths::sim_racing_dir(base_env) {
            e.insert("SIM_RACING_DIR".into(), d.to_string_lossy().into_owned());
        }
        if self.telemetry {
            e.insert("JM_TELEMETRY".into(), "1".into());
            e.insert("JM_TELEMETRY_PORT".into(), crate::dash_ui::default_port().to_string());
        } else {
            e.remove("JM_TELEMETRY");
        }
        Ok(LaunchSpec { program: bin.to_string_lossy().into_owned(), args, cwd: p.cal.clone(), env: e })
    }
}

fn strip_opt(args: &mut Vec<String>, opt: &str) {
    if let Some(i) = args.iter().position(|a| a == opt) {
        args.remove(i);
        if i < args.len() { args.remove(i); }
    }
}

fn strip_net(args: &mut Vec<String>) {
    strip_opt(args, "--join");
    strip_opt(args, "--watch");
    if let Some(i) = args.iter().position(|a| a == "--host") {
        args.remove(i);
        if args.get(i).is_some_and(|n| !n.starts_with('-')) { args.remove(i); }
    }
}

#[cfg(test)]
mod rust_tests {
    use super::*;
    use crate::qsettings::Store;

    fn setup(tag: &str) -> (PathBuf, BTreeMap<String, String>) {
        use std::os::unix::fs::PermissionsExt;
        unsafe { iq_common::test_support::scratch_home_once("racer_launch_lib") };
        let t = std::env::temp_dir().join(format!("racer_launch_rust_{}_{}", tag, std::process::id()));
        std::fs::create_dir_all(t.join("bin")).unwrap();
        let f = t.join("bin/racer");
        std::fs::write(&f, "#!/bin/sh\n").unwrap();
        std::fs::set_permissions(&f, std::fs::Permissions::from_mode(0o755)).unwrap();
        let env = [("SGW_ROOT", "/sgw"), ("SGW_RACER_BIN", f.to_str().unwrap()), ("RACER_GAME_DIR", "/cal"), ("SGW_NAME", "Ann"), ("HOME", "/home/ann")];
        (t, env.iter().map(|(a, b)| (a.to_string(), b.to_string())).collect())
    }

    #[test]
    fn the_telemetry_box_streams_on_the_rust_path() {
        let (t, env) = setup("telem");
        let w = World::default();
        let mut d = Drive::load(Store::default(), &w);
        d.telemetry = true;
        let s = d.launch_rust(&w, &env, None).unwrap();
        assert_eq!(s.env.get("JM_TELEMETRY").map(String::as_str), Some("1"), "the box turns the stream on");
        assert!(s.env.get("JM_TELEMETRY_PORT").is_some_and(|p| p.parse::<u16>().is_ok()));
        d.telemetry = false;
        let mut env2 = env.clone();
        env2.insert("JM_TELEMETRY".into(), "1".into());
        assert!(!d.launch_rust(&w, &env2, None).unwrap().env.contains_key("JM_TELEMETRY"), "off when unticked");
        drop(t);
    }

    #[test]
    fn the_settings_reach_the_racer() {
        let (t, env) = setup("reach");
        let w = World::default();
        let mut d = Drive::load(Store::default(), &w);
        d.track = 4;
        d.laps = 5;
        d.ai = 7;
        d.player = "brm".into();
        let s = d.launch_engine(&w, &env, Path::new("."), None).unwrap();
        assert!(s.program.ends_with("bin/racer"));
        let a = s.args.join(" ");
        assert!(a.contains("--data /sgw/SAT/jrpkg/data/gamedata --track monza --laps 5 --ai 6 --car BRM --cal /cal"), "{a}");
        assert!(!a.contains("--start") && !a.contains("--pack"), "the start is built from the game data: {a}");
        assert!(!s.env.contains_key("RACER_START_DIR"));
        assert_eq!(s.env["RACER_GLUE_DIR"], "/sgw/SAT/racer/glue");
        assert_eq!(s.env["RACER_FFB_TABLE"], "/sgw/SAT/racer/ffb/crossply_ffb_data.jl");
        assert_eq!(s.env["RACER_BUILD_DATA"], "/sgw/SAT/racer");
        assert_eq!(s.env["SGW_NAME"], "Ann");
        assert_eq!(s.env["SIM_RACING_DIR"], "/home/ann/sgw/Sim Racing");
        assert_eq!(s.cwd, PathBuf::from("/cal"));
        let mut env = env.clone();
        env.insert("SIM_RACING_ROUEN".into(), "1".into());
        for (i, want) in [(0, "zandvort"), (2, "nurburg"), (3, "watglen"), (5, "spa67"), (6, "rouen")] {
            d.track = i;
            assert!(d.launch_engine(&w, &env, Path::new("."), None).unwrap().args.join(" ").contains(&format!("--track {want} ")));
        }
        std::fs::remove_dir_all(t).ok();
    }

    #[test]
    fn rouen_is_offered_and_the_ai_count_is_passed() {
        use crate::model::{TRACK_KEYS, TRACK_NAMES};
        let (t, mut env) = setup("rouen");
        env.insert("SIM_RACING_ROUEN".into(), "1".into());
        let w = World::default();
        assert_eq!(TRACK_NAMES.len(), 7);
        assert_eq!(TRACK_KEYS[6], "rouen");
        assert_eq!(RUST_TRACKS.iter().map(|t| t.unwrap_or("-")).collect::<Vec<_>>(), ["zandvort", "skidpad", "nurburg", "watglen", "monza", "spa67", "rouen"]);
        let mut d = Drive::load(Store::default(), &w);
        d.set_track(&w, 6);
        assert_eq!(d.track, 6);
        d.set_track(&w, 99);
        assert_eq!(d.track, 6, "no track past Rouen");
        for ai in [0, 3, 6, 9] {
            d.ai = ai;
            let a = d.launch_engine(&w, &env, Path::new("."), None).unwrap().args.join(" ");
            assert!(a.contains("--track rouen ") && a.contains(&format!("--ai {} ", ai.min(6))), "{a}");
        }
        d.ai = 3;
        let u = d.rust_unsupported(&w);
        assert!(!u.iter().any(|x| x.contains("AI") && !x.starts_with("AI style") || x.contains("Rouen") || x.contains("start pack")), "{u:?}");
        let mut env_j = env.clone();
        env_j.insert("RACER_ENGINE".into(), "julia".into());
        assert!(d.launch_engine(&w, &env_j, Path::new("."), None).unwrap_err().contains("Rouen"));
        let mut env_off = env.clone();
        env_off.remove("SIM_RACING_ROUEN");
        assert!(d.launch_engine(&w, &env_off, Path::new("."), None).unwrap_err().contains("not offered yet"));
        std::fs::remove_dir_all(t).ok();
    }

    #[test]
    fn unsupported_choices_are_refused_or_listed() {
        let (t, mut env) = setup("refused");
        let w = World::default();
        let mut d = Drive::load(Store::default(), &w);
        d.track = 4;
        d.wet = 1;
        assert!(!d.rust_unsupported(&w).iter().any(|x| x.contains("Wet")), "the wet track is the Rust racer's now");
        env.remove("SGW_RACER_BIN");
        env.insert("PATH".into(), "/nonexistent".into());
        assert!(d.launch_engine(&w, &env, Path::new("."), None).unwrap_err().contains("not found"));
        std::fs::remove_dir_all(t).ok();
    }

    #[test]
    fn the_wet_setting_becomes_the_wet_flag() {
        let (t, env) = setup("wet");
        let mut w = World::default();
        let mut d = Drive::load(Store::default(), &w);
        d.track = 3;
        let flags = |d: &mut Drive, w: &World| d.launch_engine(w, &env, Path::new("."), None).unwrap().args.join(" ");
        w.radial = true; d.wet = 0;
        assert!(!flags(&mut d, &w).contains("--wet"));
        d.wet = 1;
        let a = flags(&mut d, &w);
        assert!(a.contains("--wet 4"), "{a}");
        assert_eq!(d.launch_env_wetness(&w), Some("4"), "the Julia path and the racer agree on level 4");
        w.radial = false;
        assert!(!flags(&mut d, &w).contains("--wet"));
        assert_eq!(d.launch_env_wetness(&w), None);
        w.radial = true; d.wet = 1;
        assert!(!d.rust_unsupported(&w).iter().any(|x| x.contains("Wet")));
        std::fs::remove_dir_all(t).ok();
    }

    #[test]
    fn the_skidpad_starts_alone_in_practice_and_dry() {
        let (t, env) = setup("skidpad");
        let mut w = World::default();
        w.radial = true;
        let mut d = Drive::load(Store::default(), &w);
        d.track = 1;
        d.ai = 5; d.wet = 1;
        let a = d.launch_engine(&w, &env, Path::new("."), None).unwrap().args.join(" ");
        assert!(a.contains("--track skidpad ") && a.contains("--ai 0 ") && a.contains("--mode practice") && !a.contains("--wet"), "{a}");
        d.mode = 1;
        let a = d.launch_engine(&w, &env, Path::new("."), None).unwrap().args.join(" ");
        assert!(a.contains("--mode practice") && !a.contains("--qual"), "{a}");
        assert_eq!(crate::model::TRACK_KEYS[1], "skidpad");
        std::fs::remove_dir_all(t).ok();
    }

    #[test]
    fn the_lobbys_plan_becomes_racer_flags() {
        let (t, env) = setup("net");
        let w = World::default();
        let plan = |mode: &str, extra: &str| format!(r#"{{"game":"juliaracer","mode":"{mode}","name":"Hanna","colour":"sky","port":47811,{extra}"seats":[{{"index":0,"kind":"here","name":"Hanna","colour":"orange"}},{{"index":1,"kind":"net","name":"Jonas"}},{{"index":2,"kind":"ai","name":""}}]}}"#);
        let mut d = Drive::load(Store::default(), &w);
        d.track = 4;
        d.apply_plan(&plan("host", r#""password":"tulip","#));
        let s = d.launch_engine(&w, &env, Path::new("."), None).unwrap();
        let a = s.args.join(" ");
        assert!(a.contains("--host 47811 --name Hanna --seat-names Hanna,Jonas"), "{a}");
        assert!(!a.contains("tulip"));
        assert_eq!(s.env["JM_NET_PASSWORD"], "tulip");
        assert_eq!(s.env["SGW_NAME"], "Hanna");
        assert!(a.contains("--seat-colours orange,"), "the table's colours go to the game: {a}");
        assert_eq!(s.env["SGW_COLOUR"], "orange");
        let mut d = Drive::load(Store::default(), &w);
        d.track = 4;
        d.apply_plan(&plan("join", r#""address":"192.168.1.20:47900","#));
        let a = d.launch_engine(&w, &env, Path::new("."), None).unwrap().args.join(" ");
        assert!(a.contains("--join 192.168.1.20:47900 --name Hanna"), "{a}");
        let mut d = Drive::load(Store::default(), &w);
        d.track = 4;
        d.apply_plan(&plan("local", ""));
        let s = d.launch_engine(&w, &env, Path::new("."), None).unwrap();
        assert!(!s.args.iter().any(|x| x == "--host" || x == "--join"));
        std::fs::remove_dir_all(t).ok();
    }

    #[test]
    fn the_julia_switch_keeps_the_julia_launch() {
        let (t, mut env) = setup("julia");
        env.insert("RACER_ENGINE".into(), "julia".into());
        let w = World::default();
        let mut d = Drive::load(Store::default(), &w);
        let s = d.launch_engine(&w, &env, Path::new("."), None).unwrap();
        assert!(s.args.contains(&"drive_native_mtk.jl".to_string()));
        assert_eq!(s.env["TRACK"], TRACK_KEYS[d.track]);
        std::fs::remove_dir_all(t).ok();
    }

    #[test]
    fn a_fresh_install_starts_the_racer_low_end() {
        let (t, env) = setup("lowend");
        let mut w = World::default();
        w.native_res = Some((2560, 1440));
        let mut d = Drive::load(Store::default(), &w);
        let flags = |d: &mut Drive| d.launch_engine(&w, &env, Path::new("."), None).unwrap().args.join(" ") + " ";
        assert_eq!(d.gfx_preset, 0, "Low-end is the default");
        let a = flags(&mut d);
        assert!(a.contains("--size 1280x720 ") && a.contains("--msaa 0 ") && a.contains("--mirror-detail low "), "{a}");
        let wa = d.window_args(&w).join(" ") + " ";
        assert!(wa.contains("--size 1280x720 ") && wa.contains("--msaa 0 ") && wa.contains("--mirror-detail low "), "a replay too: {wa}");
        assert_eq!(d.store.str_or("gfx/preset", ""), "low");
        d.set_gfx(&w, "msaa", 0);
        assert_eq!(d.gfx_preset, 1);
        assert!(flags(&mut d).contains("--msaa 8 "));
        assert_eq!(d.store.str_or("gfx/preset", ""), "custom");
        d.set_gfx(&w, "mirror-detail", 0);
        d.set_gfx(&w, "res", 0);
        assert!(flags(&mut d).contains("--mirror-detail full ") && !flags(&mut d).contains("--size "), "native: no --size");
        d.set_gfx_preset(&w, 0);
        assert!(d.gfx_is_low(&w) && flags(&mut d).contains("--size 1280x720 --") && flags(&mut d).contains("--msaa 0 "));
        d.set_gfx(&w, "msaa", 1);
        let again = Drive::load(d.store.clone(), &w);
        assert_eq!((again.gfx_preset, again.msaa, again.res, again.mirror_detail), (1, 1, w.low_res_index(), 1));
        let mut old = Store::default();
        old.set("gfx/res", "1920x1080");
        old.set("gfx/msaa", "8");
        let o = Drive::load(old, &w);
        assert_eq!((o.gfx_preset, o.msaa, o.mirror_detail), (1, 0, 0));
        assert_eq!(w.res_values()[o.res], "1920x1080");
        let mut wj = w.clone();
        wj.gfx_julia = true;
        let j = Drive::load(Store::default(), &wj);
        assert_eq!((j.gfx_preset, j.res, j.msaa_value(), j.mirror_detail), (1, 0, "8", 0));
        std::fs::remove_dir_all(t).ok();
    }

    #[test]
    fn the_sessions_settings_become_racer_flags() {
        let (t, env) = setup("session");
        let w = World::default();
        let mut d = Drive::load(Store::default(), &w);
        d.track = 3;
        let flags = |d: &mut Drive| d.launch_engine(&w, &env, Path::new("."), None).unwrap().args.join(" ");
        d.mode = 0; d.qual = true; d.ai_pct = 85; d.ai_style = "racecraft".into(); d.aggr = 0.75; d.inclim = 20; d.incmax = 50;
        let a = flags(&mut d);
        assert!(a.contains("--mode practice") && !a.contains("--qual") && a.contains("--ai-pct 85") && a.contains("--ai-style full --ai-aggr 0.75") && a.contains("--inc-limit 20 --inc-max 50"), "{a}");
        d.mode = 1;
        let a = flags(&mut d);
        assert!(a.contains("--mode race") && a.contains("--qual"), "{a}");
        d.qual = false;
        assert!(!flags(&mut d).contains("--qual"));
        assert!(flags(&mut d).contains("--pit-repairs realistic"));
        d.set_pit_repairs(1);
        assert!(flags(&mut d).contains("--pit-repairs quick"));
        assert_eq!(d.store.get("session/pit_repairs"), Some("quick"));
        assert_eq!(racer_net::settings::get(&d.race_settings(&w), "--pit-repairs"), Some("quick"));
        d.set_pit_repairs(0);
        d.ai_style = "line".into();
        let a = flags(&mut d);
        assert!(a.contains("--ai-style simple") && !a.contains("--ai-aggr"), "{a}");
        assert!(!d.rust_unsupported(&w).iter().any(|x| x.starts_with("AI style")));
        assert_eq!(d.ai_style, "line", "(the stored value is unchanged)");
        d.ai_style = "racecraft".into();
        assert!(!d.rust_unsupported(&w).iter().any(|x| x.starts_with("AI style")));
        assert_eq!(Drive::load(Store::default(), &w).ai_style, "racecraft");
        for (saved, want) in [("line", "line"), ("racecraft", "racecraft")] {
            let mut st = Store::default(); st.set("session/ai_style", saved);
            assert_eq!(Drive::load(st, &w).ai_style, want);
        }
        d.full = false;
        let a = flags(&mut d);
        assert!(!a.contains("--sound") && !a.contains("--ffb") && !a.contains("--no-drive-log") && !a.contains("--no-replay") && !a.contains("--fullscreen"), "{a}");
        d.mute = true; d.noffb = true; d.drivelog = false; d.replay = false; d.full = true;
        let a = flags(&mut d);
        assert!(a.contains("--sound off") && a.contains("--ffb off") && a.contains("--no-drive-log") && a.contains("--no-replay") && a.contains("--fullscreen"), "{a}");
        d.mirror_detail = 0;
        assert!(flags(&mut d).contains("--mirror-detail full"), "the mirror detail is passed");
        d.mirror_detail = 2;
        assert!(flags(&mut d).contains("--mirror-detail auto") && d.window_args(&w).iter().any(|x| x == "auto"));
        d.mirror_detail = 0;
        assert!(!flags(&mut d).contains("--head-tracker"), "head tracker off: not passed");
        d.head_tracker = true;
        d.head_sens = 125;
        assert!(flags(&mut d).contains("--head-tracker --head-sens 1.25") && d.window_args(&w).iter().any(|x| x == "--head-tracker"));
        d.head_tracker = false;
        d.head_sens = 100;
        d.show_fps = false;
        assert!(!flags(&mut d).contains("--show-fps") && !d.window_args(&w).iter().any(|x| x == "--show-fps"));
        d.show_fps = true;
        assert!(flags(&mut d).contains("--show-fps") && d.window_args(&w).iter().any(|x| x == "--show-fps"));
        d.show_fps = false;
        for (i, v) in ["8", "4", "2", "0"].iter().enumerate() {
            d.msaa = i;
            assert!(flags(&mut d).contains(&format!("--msaa {v} ")), "choice {i}");
            assert_eq!(d.store.str_or("gfx/msaa", ""), *v, "the choice is kept");
            let wa = d.window_args(&w);
            assert!(wa.windows(2).any(|p| p[0] == "--msaa" && p[1] == *v), "{wa:?}");
            assert!(!d.rust_unsupported(&w).iter().any(|x| x.contains("Anti-aliasing")));
        }
        d.msaa = 0;
        let u = d.rust_unsupported(&w);
        for gone in ["Mute", "No force feedback", "Qualifying", "AI strength", "Full screen", "Practice vs Race"] { assert!(!u.iter().any(|x| x.contains(gone)), "{gone} still listed: {u:?}"); }
        std::fs::remove_dir_all(t).ok();
    }

    #[test]
    fn the_race_a_hosts_launcher_shows_is_the_race_its_game_gets() {
        use racer_net::settings as rs;
        let (t, env) = setup("hostset");
        let mut w = World::default();
        w.radial = true;
        w.has55 = true;
        w.cars55 = (0..9).map(|k| (format!("Car {k}"), format!("55s{k}"))).collect();
        let mut d = Drive::load(Store::default(), &w);
        let mut n = 0;
        for k in 0..8 {
            d.track = k % (crate::model::TRACK_MAX + 1);
            d.mode = k % 2; d.qual = k % 3 == 0; d.wet = k % 2; d.ai = 3 + k as i64; d.laps = 1 + k as i64;
            d.ai_style = if k % 2 == 0 { "racecraft" } else { "line" }.into(); d.aggr = 0.1 * k as f64;
            d.carset = if k >= 4 { "55" } else { "67" }.into(); d.tyre = if k == 5 { "radial" } else { "crossply" }.into();
            let Ok(spec) = d.launch_engine(&w, &env, Path::new("."), None) else { continue };
            let mut game = rs::from_args(&spec.args);
            let mut shown = d.race_settings(&w);
            shown.retain(|e| !matches!(e.0.as_str(), "--host-name" | "--humans"));
            game.sort(); shown.sort();
            assert_eq!(shown, game, "track {}", d.track);
            n += 1;
        }
        assert!(n >= 6, "{n} cases");
        std::fs::remove_dir_all(t).ok();
    }

    #[test]
    fn the_1955_cars_launch_on_the_rust_path() {
        let (t, env) = setup("x55");
        let mut w = World::default();
        w.has55 = true;
        w.cars55 = (0..9).map(|k| (format!("Car {k}"), format!("55s{k}"))).collect();
        let mut d = Drive::load(Store::default(), &w);
        d.carset = "55".into();
        d.track = 3;
        d.tyre = "crossply".into();
        d.player = "55s6".into();
        d.ai = 8;
        let a = d.launch_engine(&w, &env, Path::new("."), None).unwrap().args.join(" ");
        assert!(a.contains("--track watglen --laps") && a.contains("--ai 8 --set 55 --tyre crossply --car 55s6 --cal /cal"), "{a}");
        d.ai = 12;
        assert!(d.launch_engine(&w, &env, Path::new("."), None).unwrap().args.join(" ").contains("--ai 8 "));
        d.player = "lotus".into();
        assert!(d.launch_engine(&w, &env, Path::new("."), None).unwrap().args.join(" ").contains("--set 55 --tyre crossply --car 55s0 "));
        d.player = "55s3".into();
        let u = d.rust_unsupported(&w);
        assert!(!u.iter().any(|x| x.contains("Tyre") || x.contains("radial") || x.contains("setups")), "{u:?}");
        let mut wg = w.clone();
        wg.garage_file = Some("g.json".into());
        assert!(d.rust_unsupported(&wg).iter().any(|x| x.contains("setups")));
        let s = d.launch_engine(&wg, &env, Path::new("."), None).unwrap();
        assert!(!s.args.iter().any(|x| x.contains("g.json")) && !s.env.contains_key("JM_GARAGE"));
        d.tyre = "radial".into();
        assert!(!d.rust_unsupported(&w).iter().any(|x| x.contains("radial")), "{:?}", d.rust_unsupported(&w));
        let a = d.launch_engine(&w, &env, Path::new("."), None).unwrap().args.join(" ");
        assert!(a.contains("--set 55") && a.contains("--tyre radial"), "{a}");
        d.tyre = "crossply".into();
        let a = d.launch_engine(&w, &env, Path::new("."), None).unwrap().args.join(" ");
        assert!(a.contains("--set 55") && a.contains("--tyre crossply"), "{a}");
        let w67 = World::default();
        let mut d = Drive::load(Store::default(), &w67);
        d.track = 4; d.ai = 8;
        let a = d.launch_engine(&w67, &env, Path::new("."), None).unwrap().args.join(" ");
        assert!(a.contains("--ai 6 ") && !a.contains("--set"), "{a}");
        std::fs::remove_dir_all(t).ok();
    }
    #[test]
    fn a_fresh_profile_runs_the_1955_cars_on_modern_tyres() {
        let (t, env) = setup("tyre55");
        let mut w = World::default();
        w.has55 = true;
        w.cars55 = (0..9).map(|k| (format!("Car {k}"), format!("55s{k}"))).collect();
        let mut d = Drive::load(Store::default(), &w);
        assert_eq!(d.tyre, "radial");
        d.set_car_set(&w, "55");
        d.track = 3;
        assert!(!d.crossply_on(&w));
        let a = d.launch_engine(&w, &env, Path::new("."), None).unwrap().args.join(" ");
        assert!(a.contains("--set 55") && a.contains("--tyre radial"), "{a}");
        assert_eq!(racer_net::settings::get(&d.race_settings(&w), "--tyre"), Some("radial"));
        d.set_tyre(&w, "period");
        assert!(d.crossply_on(&w));
        let a = d.launch_engine(&w, &env, Path::new("."), None).unwrap().args.join(" ");
        assert!(a.contains("--tyre crossply"), "{a}");
        assert_eq!(racer_net::settings::get(&d.race_settings(&w), "--tyre"), Some("crossply"));
        let saved = d.store.clone();
        let d2 = Drive::load(saved, &w);
        assert_eq!(d2.tyre, "crossply");
        let mut j = Drive::load(Store::default(), &w);
        j.set_tyre(&w, "crossply");
        j.apply_host_race(&w, "--track watglen\n--set 55\n--laps 3\n");
        assert_eq!(j.tyre, "radial");
        j.apply_host_race(&w, "--track watglen\n--set 55\n--tyre crossply\n");
        assert_eq!(j.tyre, "crossply");
        std::fs::remove_dir_all(t).ok();
    }
    fn plan(mode: &str, seats: &[(&str, &str, i64, &str, &str)]) -> String {
        let seats: Vec<String> = seats.iter().enumerate().map(|(i, (kind, dev, scr, name, snd))| format!(
            r#"{{"index": {i}, "kind": "{kind}", "device": "{dev}", "screen": {scr}, "name": "{name}", "sound": "{snd}", "colour": "{}"}}"#, iq_sgwplay::seats::PLAYER_COLOURS[i].0)).collect();
        format!(r#"{{"game": "juliaracer", "mode": "{mode}", "seats": [{}], "address": "", "port": 0, "password": "", "name": "", "extra": []}}"#, seats.join(","))
    }
    fn opt<'a>(a: &'a [String], k: &str) -> Option<&'a str> { a.iter().position(|x| x == k).and_then(|i| a.get(i + 1)).map(|s| s.as_str()) }

    fn specs_for(tag: &str, raw: &str) -> Vec<LaunchSpec> {
        let (t, mut env) = setup(tag);
        env.insert("SIM_RACING_DIR".into(), "/files".into());
        let w = World::default();
        let mut d = Drive::load(Store::default(), &w);
        d.apply_plan(raw);
        let v = d.launch_engine_seats(&w, &env, Path::new("."), None).unwrap();
        drop(t);
        v
    }

    #[test]
    fn several_players_here_get_windows_even_with_full_screen_chosen() {
        let raw = plan("local", &[("here", "keyboard", 0, "Ann", ""), ("here", "evdev:/dev/input/by-id/usb-a", 1, "Bob", ""), ("here", "evdev:/dev/input/by-id/usb-b", 1, "Cy", "")]);
        let (t, mut env) = setup("tiles");
        env.insert("SIM_RACING_DIR".into(), "/files".into());
        let w = World::default();
        let mut d = Drive::load(Store::default(), &w);
        d.full = true;
        d.apply_plan(&raw);
        let v = d.launch_engine_seats(&w, &env, Path::new("."), None).unwrap();
        drop(t);
        assert_eq!(v.len(), 3);
        let tiles: Vec<Option<&str>> = v.iter().map(|s| s.env.get(iq_sgwplay::windows_here::ENV).map(String::as_str)).collect();
        assert_eq!(tiles, [Some("3,0,1"), Some("3,0,2"), Some("3,1,2")], "Ann alone on monitor 1, Bob and Cy side by side on monitor 2");
        for s in &v {
            assert!(!s.args.iter().any(|a| a == "--fullscreen") && !s.env.contains_key("JM_FULLSCREEN"), "never full screen: {:?}", s.args);
        }
        let (t, mut env) = setup("tiles1");
        env.insert("SIM_RACING_DIR".into(), "/files".into());
        let mut d = Drive::load(Store::default(), &w);
        d.full = true;
        d.apply_plan(&plan("local", &[("here", "keyboard", 0, "Ann", ""), ("ai", "", 0, "", "")]));
        let one = d.launch_engine_seats(&w, &env, Path::new("."), None).unwrap();
        drop(t);
        assert!(one[0].args.iter().any(|a| a == "--fullscreen") || one[0].env.contains_key("JM_FULLSCREEN"), "{:?}", one[0].args);
        assert!(!one[0].env.contains_key(iq_sgwplay::windows_here::ENV));
    }

    #[test]
    fn a_watcher_starts_its_game_watching() {
        let named = |raw: String, n: &str| raw.replace(r#""password": "", "name": """#, &format!(r#""password": "", "name": "{n}", "colour": "orange""#));
        let raw = named(plan("join", &[("here", "keyboard", 0, "Cy", "")]), "Cy").replace(r#""address": """#, r#""address": "192.168.1.5:47700", "watch_only": true"#);
        let v = specs_for("watch", &raw);
        assert_eq!(v.len(), 1);
        assert_eq!(opt(&v[0].args, "--watch"), Some("192.168.1.5:47700"), "{:?}", v[0].args);
        assert!(!v[0].args.iter().any(|a| a == "--join"));
        let joiner = specs_for("joinr", &named(plan("join", &[("here", "keyboard", 0, "Bo", "")]), "Bo").replace(r#""address": """#, r#""address": "192.168.1.5:47700""#));
        assert!(opt(&joiner[0].args, "--join").is_some() && !joiner[0].args.iter().any(|a| a == "--watch"));
        let (t, mut env) = setup("nowatch");
        env.insert("SIM_RACING_DIR".into(), "/files".into());
        let w = World::default();
        let mut d = Drive::load(Store::default(), &w);
        d.apply_plan(&plan("host", &[("here", "keyboard", 0, "Ann", ""), ("net", "", 0, "", "")]));
        d.watchers_ok = false;
        let h = d.launch_engine_seats(&w, &env, Path::new("."), None).unwrap();
        drop(t);
        assert!(h[0].args.iter().any(|a| a == "--no-watchers"), "{:?}", h[0].args);
    }

    #[test]
    fn one_seat_starts_one_racer_as_before() {
        let v = specs_for("one", &plan("local", &[("here", "keyboard", 0, "Ann", "alsa_out.a"), ("ai", "", 0, "", "")]));
        assert_eq!(v.len(), 1);
        let a = &v[0].args;
        for o in ["--monitor", "--device", "--seat-dir", "--host", "--join", "--seat"] { assert!(!a.iter().any(|x| x == o), "{o} in a single seat's command line: {a:?}"); }
        assert!(!v[0].env.contains_key(iq_sgwplay::windows_here::ENV), "PO 12-11: one player keeps the game's own window or full screen");
        assert!(!v[0].env.contains_key("PIPEWIRE_NODE"), "a single seat plays to the default output as today");
    }

    #[test]
    fn two_seats_start_a_host_and_a_joiner_each_with_its_own_monitor_pad_files_sound_and_name() {
        let v = specs_for("two", &plan("local", &[("here", "evdev:/dev/input/by-id/usb-wheel-event-joystick", 0, "Ann", "alsa_output.hdmi0"), ("here", "keyboard", 1, "Bob", "alsa_output.usb-headset"), ("ai", "", 0, "", "")]));
        assert_eq!(v.len(), 2);
        let (h, j) = (&v[0].args, &v[1].args);
        let port = opt(h, "--host").expect("seat 1 hosts").to_string();
        assert!(port.parse::<u16>().is_ok());
        assert_eq!(opt(j, "--join"), Some(format!("127.0.0.1:{port}").as_str()));
        assert!(!j.iter().any(|x| x == "--host") && !h.iter().any(|x| x == "--join"));
        assert_eq!((opt(h, "--name"), opt(j, "--name")), (Some("Ann"), Some("Bob")));
        assert_eq!((opt(h, "--monitor"), opt(j, "--monitor")), (Some("0"), Some("1")));
        let tile = |s: &LaunchSpec| s.env.get(iq_sgwplay::windows_here::ENV).cloned();
        assert_eq!((tile(&v[0]), tile(&v[1])), (Some("2,0,1".into()), Some("2,0,1".into())));
        assert!(!h.iter().chain(j.iter()).any(|x| x == "--fullscreen") && !v[0].env.contains_key("JM_FULLSCREEN"));
        assert_eq!(opt(h, "--device"), Some("evdev:/dev/input/by-id/usb-wheel-event-joystick"));
        assert_eq!(opt(j, "--device"), None, "the keyboard seat names no controller");
        assert_eq!((opt(h, "--seat-dir"), opt(j, "--seat-dir")), (Some("/files/seat1"), Some("/files/seat2")));
        assert_eq!(opt(h, "--seat-names"), Some("Ann,Bob"));
        let sound = |s: &LaunchSpec| (s.env.get("PIPEWIRE_NODE").cloned(), s.env.get("PULSE_SINK").cloned());
        assert_eq!(sound(&v[0]), (Some("alsa_output.hdmi0".into()), Some("alsa_output.hdmi0".into())));
        assert_eq!(sound(&v[1]), (Some("alsa_output.usb-headset".into()), Some("alsa_output.usb-headset".into())));
        let pw = v[0].env.get("JM_NET_PASSWORD").expect("a one-off table password");
        assert_eq!(v[1].env.get("JM_NET_PASSWORD"), Some(pw));
        assert!(!pw.is_empty() && !h.iter().chain(j.iter()).any(|x| x == pw), "the password stays out of the process list");
    }

    #[test]
    fn three_seats_one_host_two_joiners_and_a_seat_without_sound_uses_the_default_output() {
        let v = specs_for("three", &plan("local", &[("here", "keyboard", 0, "Ann", "x.one"), ("here", "evdev:/dev/input/by-id/usb-a", 1, "Bob", ""), ("here", "evdev:/dev/input/by-id/usb-b", 2, "Cy", "x.three")]));
        assert_eq!(v.len(), 3);
        let port = opt(&v[0].args, "--host").unwrap().to_string();
        for (k, s) in v.iter().enumerate().skip(1) {
            assert_eq!(opt(&s.args, "--join"), Some(format!("127.0.0.1:{port}").as_str()), "seat {k}");
            assert_eq!(opt(&s.args, "--monitor"), Some(k.to_string().as_str()));
            assert_eq!(opt(&s.args, "--seat-dir"), Some(format!("/files/seat{}", k + 1).as_str()));
        }
        assert_eq!(opt(&v[0].args, "--name"), Some("Ann"));
        assert_eq!(opt(&v[0].args, "--seat-names"), Some("Ann,Bob,Cy"));
        assert_eq!(opt(&v[2].args, "--colour"), Some("yellow"), "the seat's own colour reaches its racer (PO 12-21: the third colour is yellow)");
        assert!(!v[1].env.contains_key("PIPEWIRE_NODE") && !v[1].env.contains_key("PULSE_SINK"), "no output of its own: the default sink");
        assert_eq!(v[2].env.get("PULSE_SINK").map(String::as_str), Some("x.three"));
        let mut mons: Vec<&str> = v.iter().map(|s| opt(&s.args, "--monitor").unwrap()).collect();
        mons.dedup();
        assert_eq!(mons.len(), 3, "a monitor each");
    }

    #[test]
    fn a_shared_screen_stays_one_window() {
        let raw = plan("local", &[("here", "keyboard", 0, "Ann", ""), ("here", "evdev:/dev/input/by-id/usb-a", 0, "Bob", "")]).replace("\"extra\"", "\"share_screen\": true, \"extra\"");
        assert_eq!(specs_for("shared", &raw).len(), 1);
    }

    #[test]
    fn a_hosting_lobby_keeps_its_port_and_the_other_seats_join_it() {
        let raw = plan("host", &[("here", "keyboard", 0, "Ann", ""), ("here", "evdev:/dev/input/by-id/usb-a", 1, "Bob", ""), ("net", "", 0, "", "")]).replace("\"port\": 0", "\"port\": 47711");
        let v = specs_for("host", &raw);
        assert_eq!(v.len(), 2);
        assert_eq!(opt(&v[0].args, "--host"), Some("47711"));
        assert_eq!(opt(&v[1].args, "--join"), Some("127.0.0.1:47711"));
    }
}
