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

