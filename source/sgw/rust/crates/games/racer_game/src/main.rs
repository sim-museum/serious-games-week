// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
#![cfg_attr(windows, windows_subsystem = "windows")]
use racer_game::{tracks_dir, Driver, SessionSource};
use racer_session::SessionOpts;
use racer_view::view::{self, Config};
use std::path::PathBuf;
use std::sync::Arc;

fn arg(args: &[String], k: &str) -> Option<String> { args.iter().position(|a| a == k).and_then(|i| args.get(i + 1)).cloned() }

const USAGE: &str = "Sim Racing: racer [options]
  --data <dir>        the game data root (or RACER_DATA)
  --track <name>      monza, nurburg, spa67, watglen, zandvort, skidpad (the test area: you alone, practice) (default monza)
  --set 55|67         the car set (default 67)
  --tyre <t>          the 1955 cars' tyres: modern (the default; also radial) or period (period accurate; also crossply);
                      the 1967 cars always run modern tyres
  --car <name>        the car (a 1967 car, or a 1955 key 55s0..55s8)
  --ai <n>            computer cars (1967: 0-6, 1955: 0-8)
  --ai-style full|simple   the computer drivers' style (default full: they race each other; simple: they follow the line and keep off
                      the other cars; the Julia names racecraft and line are the same two)
  --laps <n>          race laps (default 3)
  --wet <1..7>        track wetness (1 = dry)
  --drive person|auto|in:<trace>   who drives your car (default person)
  --mode race|practice  the session (default race)
  --pack <dir>        use a start pack (--start is the old name); --pack-check checks it
  --host [port] / --join <host>   network race (--name, --password, --seat-names a,b,..); a joiner takes the host's track and race settings
  --field-car <car>   build the computer cars' field around this car instead of yours (a network race: the host's car)
  --field-skip <a,b>  leave these cars out of the computer cars' field (a network race: the joiners' cars, from the host)
  --cal <dir>         the controller calibration folder (or RACER_CAL_DIR)
  --glue <dir>        the track glue folder (RACER_GLUE_DIR)
  --ffb-table <file>  the force-feedback table (RACER_FFB_TABLE)
  --size <W>x<H>      picture size for --shots
  --shots <list>      take pictures and exit (--out <dir>)
  --qual [--practice-min M]   qualifying before the race
  --ai-pct <30..200> --ai-aggr <0..1>   the computer drivers' pace and aggression
  --inc-limit <n> --inc-max <n>   incident limits
  --pit-repairs quick|realistic   how long the crew takes to repair the car in your pit stall (default realistic: 10 to 90 s; quick: 5 to 25 s)
  --sound auto|on|off|record --ffb auto|on|off|record   sound and force feedback
  --monitor <n>       full screen on the lobby's screen n (0 is the primary monitor, then left to right; default: the primary monitor, or a window)
  --seat <n>          seat n of a couch race (1 the first): a seat without --device drives by keyboard, never another seat's
                      controller; seats after the first use their own controller's calibration, not joystick.conf (item 52)
  --device <id>       drive with only this controller (seat id evdev:/dev/input/by-id/<link>); absent: the keyboard
  --seat-dir <dir>    this seat's player files, drive log and replay (SIM_RACING_DIR)
  --no-drive-log --no-replay --fullscreen --no-stall-start   the log, replay and window switches
  --no-cull --no-interp --no-objects   measuring aids
  --show-fps          show the frame rate (fps, ms per frame) in the corner; the F key switches it in the race and in replays
  --aids-off          a network race without aids for anyone (the host's rule: no automatic gears, AI driver or Shift+R)
  --msaa 8|4|2|0      smoothing (anti-aliasing) samples of the 3D view and the HUD (the launcher's Smoothing; 0 off; default 4; a count the GPU cannot do falls back to the next lower one)
  --mirror-detail full|low|auto   the mirrors' detail: full (default), low (only the road, the near scenery and the cars), auto (low while the frame rate is poor)
  --head-tracker      cockpit view follows the head tracker (opentrack UDP on 127.0.0.1:4242); H recentres
  --head-sens <x>     the head tracker's sensitivity, 0.5 to 2.0 (default 1.0)
  --replay <file.jrt> play a saved race replay (needs --data; --track, --car, --set as the race had; Enter pause, , . speed, Left Right seek, Esc or Q leave)
  --smoke             start, check and exit (or SGW_SMOKE=1)
  --verbose, -v       messages to the terminal (default: the log file racer.log; also SGW_LOG=verbose)
  --help, -h          this text
Keys in a race: W / S or Up / Down throttle and brake, A / D or Left / Right steer, E / Q shift up / down, C clutch, G automatic gearbox,
  V cockpit / chase view, , look left and . look right while held (both: look back), H recentre the head tracker, B control band,
  Z map zoom, P AI driver, Pause pause, R restart, Shift+R recover the car, F frame rate, F11 full screen, Esc leave.
  A gamepad: L3 looks left and R3 right (both: back); the launcher's Calibrate page sets the look buttons of any controller.
  In a replay: Enter pause, , and . slower / faster, Left / Right seek, V camera, C next car, Q or Esc leave (the look buttons look).";

static MOVED_CAR: std::sync::OnceLock<String> = std::sync::OnceLock::new();
static WATCHING: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
fn watching() -> bool { WATCHING.get().copied().unwrap_or(false) }

static QUIET: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
fn start_failed(why: &str) { racer_launcher::startnote::failed(why, QUIET.get().copied().unwrap_or(true)); }

fn my_colour_key(args: &[String]) -> String {
    arg(args, "--colour").or_else(|| std::env::var("SGW_COLOUR").ok()).unwrap_or_default().trim().to_string()
}

pub fn player_label(args: &[String], car: &str) -> String {
    let name = arg(args, "--name").or_else(|| std::env::var("SGW_NAME").ok()).unwrap_or_default();
    if name.trim().is_empty() { return String::new(); }
    iq_sgwplay::seats::window_label(&name, &racer_build::field::car_display(car))
}

fn car_note(data: &std::path::Path) -> Option<String> {
    let key = MOVED_CAR.get()?;
    let name = if key.to_ascii_lowercase().starts_with("55") {
        racer_launcher::carset55::cars55(data).and_then(|c| c.into_iter().find(|(_, k)| k.eq_ignore_ascii_case(key)).map(|c| c.0))
            .or_else(|| racer_build::field::ALL55.iter().find(|e| e.0.eq_ignore_ascii_case(key)).map(|e| e.1.to_string()))
    } else {
        racer_launcher::model::player_cars().into_iter().find(|(_, k)| k.eq_ignore_ascii_case(key)).map(|c| c.0)
    }.unwrap_or_else(|| key.clone());
    Some(format!("Your car was taken: you drive the {name} in this race."))
}
const CAR_NOTE_TICKS: u64 = 480;

fn hosts_race(args: Vec<String>) -> Vec<String> {
    let Some(j) = arg(&args, "--join") else { return args };
    if args.iter().any(|a| a == "--replay" || a == "--help" || a == "-h") { return args; }
    use racer_net::settings as rs;
    let (host, port) = match j.rsplit_once(':') { Some((h, p)) if p.parse::<u16>().is_ok() => (h.to_string(), p.parse::<u16>().unwrap()), _ => (j.clone(), racer_net::DEFAULT_PORT) };
    let mut cfg = racer_net::Config::from_env();
    if let Some(p) = arg(&args, "--password") { cfg.password = p; }
    let envf = |k: &str, d: f64| std::env::var(k).ok().and_then(|v| v.trim().parse::<f64>().ok()).unwrap_or(d);
    let (wait, giveup) = (envf("RACER_NET_SETTINGS_WAIT", 60.0), envf("RACER_NET_SETTINGS_GIVEUP", 900.0));
    let mine = { let c = arg(&args, "--car").unwrap_or_else(|| if arg(&args, "--set").as_deref() == Some("55") { "55s0".into() } else { "Lotus".into() });
        racer_build::field::car55_key(&c).filter(|_| c.to_ascii_lowercase().starts_with("55") || arg(&args, "--set").as_deref() == Some("55")).map(|k| k.to_string())
            .or_else(|| racer_build::field::ALL67.iter().find(|(n, _)| n.eq_ignore_ascii_case(&c)).map(|e| e.0.to_string())).unwrap_or(c) };
    let stop = |why: String| -> ! { eprintln!("racer: {why}: this computer does not race its own settings in a network race; start again when the host's race runs"); start_failed(&why); iq_common::logs::finish(); std::process::exit(2) };
    eprintln!("racer: asking the host at {host}:{port} for its race (driving the {mine})");
    let probe = racer_net::SettingsProbe::open(&host, port, &cfg).unwrap_or_else(|e| stop(format!("cannot reach the host at {host}:{port}: {e}")));
    let mut probe = if watching() { probe } else { probe.with_car(&mine, &cfg)
        .with_name(&arg(&args, "--name").or_else(|| std::env::var("SGW_NAME").ok()).unwrap_or_default()) };
    let t0 = std::time::Instant::now();
    let mut said = false;
    let mut told = -1i64;
    let text = loop {
        match probe.tick() {
            Some(Ok(t)) => break t,
            Some(Err(e)) => stop(format!("the host's race settings: {e}")),
            None => {}
        }
        let el = t0.elapsed().as_secs_f64();
        if el >= giveup { stop(format!("the host at {host}:{port} did not answer in {giveup:.0} s")); }
        if el >= wait && !said { said = true; eprintln!("racer: the host at {host}:{port} has not answered in {wait:.0} s: still waiting for its race"); }
        if (el / 2.0) as i64 > told {
            told = (el / 2.0) as i64;
            let hint = if el >= 10.0 && cfg!(windows) { "; if Windows asked whether Sim Racing (racer) may use networks, allow it (private networks), as the host's answer is held until then" } else if el >= 10.0 { "; check that the host's Sim Racing has started its race and that no firewall holds UDP port {port}" } else { "" };
            racer_launcher::startnote::note(racer_launcher::startnote::Stage::Waiting, &format!("asking the host at {host}:{port} for its race ({el:.0} s){}", hint.replace("{port}", &port.to_string())));
        }
        std::thread::sleep(std::time::Duration::from_millis(20));
    };
    eprintln!("racer: the host's race came after {:.1} s ({} requests)", t0.elapsed().as_secs_f64(), probe.sent);
    racer_launcher::startnote::note(racer_launcher::startnote::Stage::Loading, "the host's race came: loading it");
    let st = rs::parse(&text);
    let mut out = rs::splice(&args, &st);
    if let Some(n) = rs::get(&st, "--humans").and_then(|v| v.trim().parse::<usize>().ok()).filter(|n| (2..=9).contains(n)) {
        let mut names = vec![String::new(); n];
        names[0] = rs::get(&st, "--host-name").unwrap_or("").replace(',', " ");
        if let Some(i) = out.iter().position(|a| a == "--seat-names") { out.drain(i..(i + 2).min(out.len())); }
        out.extend(["--seat-names".to_string(), names.join(",")]);
    }
    if let Some(yc) = rs::get(&st, "--your-car").filter(|c| !c.is_empty()) {
        if !yc.eq_ignore_ascii_case(&mine) { eprintln!("racer: another driver of this race has the {mine}: you drive the {yc}"); let _ = MOVED_CAR.set(yc.to_string()); }
        println!("net your car: {yc}");
        match out.iter().position(|a| a == "--car") { Some(i) if i + 1 < out.len() => out[i + 1] = yc.to_string(), _ => out.extend(["--car".to_string(), yc.to_string()]) }
    }
    let set55 = rs::get(&st, "--set") == Some("55");
    let fc = rs::get(&st, "--field-car").unwrap_or("").to_string();
    let car = arg(&out, "--car").unwrap_or_default();
    let ok = if set55 { racer_build::field::car55_key(&car).is_some() } else { racer_build::field::ALL67.iter().any(|(c, _)| c.eq_ignore_ascii_case(&car)) };
    if !ok {
        let pick = if set55 { racer_build::field::ALL55.iter().map(|e| e.0).find(|k| !k.eq_ignore_ascii_case(&fc)).unwrap_or("55s1") } else { racer_build::field::ALL67.iter().map(|e| e.0).find(|c| !c.eq_ignore_ascii_case(&fc)).unwrap_or("Eagle") };
        eprintln!("racer: the host races the {} cars: you drive the {pick} (your {car} is not one of them)", if set55 { "1955" } else { "1967" });
        match out.iter().position(|a| a == "--car") { Some(i) if i + 1 < out.len() => out[i + 1] = pick.to_string(), _ => out.extend(["--car".to_string(), pick.to_string()]) }
    }
    println!("net host race: {}", rs::to_text(&st).trim_end().replace('\n', "; "));
    out
}

fn net_report(s: &racer_session::Session) {
    let Some(n) = s.net.as_ref() else { return };
    let nai = s.ai.len();
    let field: Vec<String> = s.field_types().iter().map(|t| t.map_or("?".to_string(), |t| t.to_string())).collect();
    println!("net race: laps {} ai {} field {}", s.race.cfg.laps_r, nai, field.join(","));
    println!("net field names: {}", s.names().join(", "));
    println!("net people: {}", (1..=n.humans() as u8).map(|id| format!("{id}={}/{}", n.name_of(id), n.colour_of(id).unwrap_or_default())).collect::<Vec<_>>().join(" "));
    println!("net my id: {}", n.my_id());
    let set = n.opts.set_size as usize;
    let heard_ai = n.link.remote.keys().filter(|id| **id >= racer_net::AI_ID0).count();
    println!("net host field cars heard {heard_ai}");
    for d in n.drawn.iter().filter(|d| d.id < racer_net::AI_ID0) {
        let ix = racer_session::session::net_variant_pose(nai, set, d.id, d.car as usize);
        let shown: Vec<usize> = (0..set).filter(|v| s.world.poses.get(racer_session::session::net_variant_pose(nai, set, d.id, *v)).is_some_and(|p| p.y > -1000.0)).collect();
        println!("net drawn car {} type {} pose {ix} shown {:?} name {}", d.id, d.car, shown, n.name_of(d.id));
    }
}

const FLAGS: &[&str] = &["--help", "-h", "--smoke", "--pack-check", "--qual", "--fullscreen", "--no-drive-log", "--no-replay",
    "--no-stall-start", "--no-cull", "--no-interp", "--no-objects", "--head-tracker", "--aids-off", "--show-fps", "--no-watchers"];
const VALUED: &[&str] = &["--data", "--track", "--set", "--car", "--ai", "--ai-style", "--ai-pct", "--ai-aggr", "--laps", "--wet", "--tyre",
    "--watch", "--drive", "--mode", "--practice-min", "--inc-limit", "--inc-max", "--pit-repairs", "--pack", "--start", "--join", "--name", "--password",
    "--seat-names", "--seat-colours", "--colour", "--field-car", "--field-skip", "--cal", "--glue", "--ffb-table", "--size", "--shots", "--out", "--sound", "--ffb", "--monitor", "--device", "--seat", "--seat-dir", "--replay", "--mirror-detail", "--head-sens", "--msaa"];

fn unknown_option(args: &[String]) -> Option<String> {
    let mut i = 1;
    while i < args.len() {
        let a = args[i].as_str();
        if VALUED.contains(&a) { i += 2; continue; }
        if a == "--host" { i += if args.get(i + 1).is_some_and(|n| !n.starts_with('-')) { 2 } else { 1 }; continue; }
        if a.starts_with('-') && !FLAGS.contains(&a) { return Some(a.to_string()); }
        i += 1;
    }
    None
}

fn auto_starts_on_line(drive: Option<&str>, smoke: bool) -> bool { drive == Some("auto") || smoke }

fn main() {
    iq_common::platform::init();
    let mut args: Vec<String> = std::env::args().collect();
    iq_common::logs::take_verbose_flag(&mut args);
    if args.iter().skip(1).any(|a| a == "--help" || a == "-h") {
        println!("{}", USAGE);
        return;
    }
    if let Some(u) = unknown_option(&args) {
        eprintln!("racer: unknown option {u}\n{USAGE}");
        std::process::exit(2);
    }
    iq_common::logs::start("racer");
    let quiet = args.iter().any(|a| a == "--smoke" || a == "--shots") || std::env::var("SGW_SMOKE").is_ok_and(|v| !v.is_empty() && v != "0");
    let _ = QUIET.set(quiet);
    racer_launcher::startnote::note(racer_launcher::startnote::Stage::Loading, "loading the race");
    {
        let prev = std::panic::take_hook();
        std::panic::set_hook(Box::new(move |info| {
            if std::thread::current().name() == Some("main") && !racer_launcher::startnote::window_is_up() {
                let p = info.payload();
                let msg = p.downcast_ref::<&str>().map(|s| s.to_string()).or_else(|| p.downcast_ref::<String>().cloned()).unwrap_or_default();
                let first: String = msg.lines().map(str::trim).find(|l| !l.is_empty()).unwrap_or("an internal error").chars().take(200).collect();
                start_failed(&format!("the game stopped: {first}"));
            }
            prev(info);
        }));
    }
    let msaa = arg(&args, "--msaa").map_or(racer_view::gfx::DEFAULT_MSAA, |v| racer_view::gfx::parse_msaa(&v).unwrap_or_else(|| { eprintln!("racer: --msaa {v}: 8, 4, 2 or 0"); std::process::exit(2) }));
    if let Some(i) = args.iter().position(|a| a == "--watch") { args[i] = "--join".into(); let _ = WATCHING.set(true); }
    let args = hosts_race(args);
    if let Some(g) = arg(&args, "--glue") { unsafe { std::env::set_var("RACER_GLUE_DIR", g); } }
    if let Some(d) = arg(&args, "--seat-dir") { unsafe { std::env::set_var("SIM_RACING_DIR", d); } }
    if let Some(f) = arg(&args, "--ffb-table") { unsafe { std::env::set_var("RACER_FFB_TABLE", f); } }
    let smoke = args.iter().any(|a| a == "--smoke") || std::env::var("SGW_SMOKE").map_or(false, |v| !v.is_empty() && v != "0");
    let die = |e: String| -> ! { start_failed(&e); iq_common::logs::tell_terminal(&format!("racer: {e}")); iq_common::logs::exit(2) };
    let Some(data) = arg(&args, "--data").or_else(|| std::env::var("RACER_DATA").ok()) else { die("give the game data root with --data <dir> or RACER_DATA".into()) };
    let data = PathBuf::from(data);
    let track = arg(&args, "--track").unwrap_or_else(|| "monza".into());
    let laps: i64 = arg(&args, "--laps").and_then(|s| s.parse().ok()).unwrap_or(3);
    let set55 = match arg(&args, "--set").as_deref() { None | Some("67") => false, Some("55") => true, Some(s) => die(format!("--set {s}: 55 or 67")) }
        || arg(&args, "--car").is_some_and(|c| c.to_ascii_lowercase().starts_with("55") && racer_build::field::car55_key(&c).is_some());
    let max_ai = if set55 { racer_build::field::MAX_AI_55 } else { 6 };
    let nai: Option<usize> = match arg(&args, "--ai") { None => None, Some(t) => match t.trim().parse::<usize>() { Ok(n) if n <= max_ai => Some(n), _ => { eprintln!("racer: --ai {t}: 0 to {max_ai}{}", if set55 { " (the 1955 set has nine cars)" } else { " (Julia's cap)" }); std::process::exit(2) } } };
    let car = if set55 {
        let c = arg(&args, "--car").unwrap_or_else(|| "55s0".into());
        match racer_build::field::car55_key(&c) { Some(k) => k.to_string(), None => { eprintln!("racer: --car {c}: not a car of the 1955 set (55s0..55s8): the {}", racer_build::field::ALL55[0].1); racer_build::field::ALL55[0].0.to_string() } }
    } else {
        let car = arg(&args, "--car").unwrap_or_else(|| "Lotus".into());
        if !racer_build::field::ALL67.iter().any(|(c, _)| c.eq_ignore_ascii_case(&car)) { eprintln!("racer: --car {car}: not one of the 1967 cars (Lotus, Eagle, Ferrari, Brabham, Cooper, Honda, BRM): the Lotus"); }
        car
    };
    let tyre_radial = racer_session::opts::radial55_from_tyre(arg(&args, "--tyre").as_deref()).unwrap_or_else(|e| die(e));
    let wet_level: u8 = match arg(&args, "--wet") { None => 1, Some(t) => match t.trim().parse::<u8>() { Ok(l) if (1..=7).contains(&l) => l, _ => die(format!("--wet {t}: 1 (dry) to 7")) } };
    let pack_dir: Option<PathBuf> = if set55 || wet_level > 1 || racer_session::skidpad::is_skidpad(&track) { None } else { arg(&args, "--pack").or_else(|| arg(&args, "--start")).map(PathBuf::from)
        .or_else(|| if args.iter().any(|a| a == "--pack-check") { std::env::var("RACER_START_DIR").ok().filter(|d| !d.is_empty()).map(PathBuf::from) } else { None }) };
    let glue_file = pack_dir.as_ref().map_or_else(|| std::env::var("RACER_GLUE_DIR").ok().filter(|d| !d.is_empty()).map(|d| PathBuf::from(d).join(format!("{track}.glue"))).filter(|p| p.exists()), |p| racer_session::startpack::find_glue(p, &track));
    let size = arg(&args, "--size").and_then(|s| { let (w, h) = s.split_once('x')?; Some((w.parse().ok()?, h.parse().ok()?)) }).unwrap_or((view::VIEW_W, view::VIEW_H));
    let shots = match arg(&args, "--shots").map(|s| view::parse_shots(&s)).transpose() { Ok(s) => s.unwrap_or_default(), Err(e) => die(e) };
    if let Some(rp) = arg(&args, "--replay") {
        let jrt = racer_game::replay::Jrt::read(std::path::Path::new(&rp)).unwrap_or_else(|e| die(e));
        let folder = arg(&args, "--track").unwrap_or_else(|| match jrt.track.as_str() { "nurburgring" => "nurburg".into(), "zandvoort" => "zandvort".into(), "spa" => "spa67".into(), t => t.to_string() });
        eprintln!("racer: replay {rp}: {} frames, {:.1} s, {} cars, track {folder}", jrt.nframes(), jrt.duration(), jrt.ncar);
        let car = if arg(&args, "--car").is_some() || arg(&args, "--set").is_some() { car.clone() } else { jrt.body_car().unwrap_or_else(|| car.clone()) };
        eprintln!("racer: replay car body: {car}{}", if car.starts_with("55") { " (1955 set)" } else { "" });
        let nv = std::env::var("RACER_REPLAY_NETVIEW").unwrap_or_default();
        let netview = if nv == "1" || nv == "bug" { jrt.net_layout() } else { None };
        if let Some(n) = &netview { eprintln!("racer: replay shown as the live network race's view: {} AI cars, {} humans x {} chassis, others {:?}", n.nai, n.humans, n.set, n.others); }
        let cfg = Config { data_root: data, track: folder, trace: PathBuf::new(), shots, out_dir: PathBuf::from(arg(&args, "--out").unwrap_or_else(|| ".".into())), size, objects: !args.iter().any(|a| a == "--no-objects"),
            live: true, start: 0.0, car: car.clone(), nai: if netview.is_some() { 0 } else { jrt.ncar - 1 }, hud_smoke: false, no_interp: true, cull: !args.iter().any(|a| a == "--no-cull"), show_fps: args.iter().any(|a| a == "--show-fps"), mirror_detail: arg(&args, "--mirror-detail").map_or(Default::default(), |v| racer_view::mirrordetail::MirrorDetail::parse(&v).unwrap_or_else(|| die(format!("--mirror-detail {v}: full, low or auto")))), head: racer_view::headtrack::HeadCfg::from_args(&args), msaa, label: String::new(), colour: None, fullscreen: args.iter().any(|a| a == "--fullscreen"),
            monitor: arg(&args, "--monitor").and_then(|t| t.trim().parse::<usize>().ok()) };
        let windowed = cfg.shots.is_empty();
        match view::load(cfg) {
            Ok(mut l) => {
                if let Some(n) = netview.clone() {
                    let (nai, set) = (n.nai, n.set);
                    if let Err(e) = racer_view::netcars::extend_cars(&mut l, &jrt.cars[1..=nai], nai, racer_session::session::NET_SLOTS, n.humans, &|id, v| racer_session::session::net_variant_pose(nai, set, id, v)) { die(e) }
                    let src = racer_game::replay::JrtSource::new(jrt);
                    view::run_with(l, Some(Box::new(if nv == "bug" { src } else { src.with_layout(n) })), if windowed { Some(racer_view::input::InputState::keyboard()) } else { None });
                    return;
                }
                if jrt.cars.len() == jrt.ncar { if let Err(e) = racer_view::netcars::bodies(&mut l, &jrt.cars[1..], &jrt.names[1.min(jrt.names.len())..]) { eprintln!("racer: {e}: the field is drawn around your car"); } }
                if !jrt.helmets.is_empty() {
                    let by_car: Vec<_> = jrt.helmets.iter().map(|k| racer_view::helmets::parse_key(k)).collect();
                    l.helmets = racer_view::helmets::fixed_from_cars(l.models.len(), &l.pose_ix, &by_car);
                }
                view::run_with(l, Some(Box::new(racer_game::replay::JrtSource::new(jrt))), if windowed { Some(racer_view::input::InputState::keyboard()) } else { None })
            }
            Err(e) => { eprintln!("racer: {e}"); start_failed(&e); iq_common::logs::finish(); std::process::exit(1) }
        }
        return;
    }
    let num = |k: &str| arg(&args, k).and_then(|s| s.trim().parse::<f64>().ok());
    let has = |k: &str| args.iter().any(|a| a == k);
    let practice = match arg(&args, "--mode").as_deref() { None | Some("race") => false, Some("practice") => true, Some(m) => die(format!("--mode {m}: practice or race")) };
    let skidpad = racer_session::skidpad::is_skidpad(&track);
    if skidpad && (!practice || nai.is_some_and(|n| n > 0)) { eprintln!("racer: the skidpad is a test area: a practice session, no computer cars"); }
    let practice = practice || skidpad;
    let simple_ai = match arg(&args, "--ai-style").as_deref() { None | Some("full") | Some("racecraft") => false, Some("simple") | Some("line") => true, Some(st) => die(format!("--ai-style {st}: full or simple")) };
    let practice_min = num("--practice-min").or_else(|| std::env::var("JM_PRACTICE_MIN").ok().and_then(|s| s.trim().parse::<f64>().ok()));
    let hosting = args.iter().any(|a| a == "--host") && arg(&args, "--join").is_none();
    let mut book: Option<racer_net::settings::CarBook> = None;
    let field_skip: Vec<String> = if hosting {
        let set: Vec<&str> = if set55 { racer_build::field::ALL55.iter().map(|e| e.0).collect() } else { racer_build::field::ALL67.iter().map(|e| e.0).collect() };
        let mut b = racer_net::settings::CarBook::new(&set, &arg(&args, "--field-car").unwrap_or_else(|| car.clone()));
        let port = args.iter().position(|a| a == "--host").and_then(|i| args.get(i + 1)).and_then(|t| t.parse::<u16>().ok()).unwrap_or(racer_net::DEFAULT_PORT);
        let mut cfg = racer_net::Config::from_env();
        if let Some(pw) = arg(&args, "--password").or_else(|| std::env::var("JM_NET_PASSWORD").ok()).filter(|p| !p.is_empty()) { cfg.password = pw; }
        let seats: Vec<String> = arg(&args, "--seat-names").map(|t| t.split(',').map(|x| x.trim().to_string()).collect()).unwrap_or_default();
        let expected = racer_session::netrace::humans_of(&seats) - 1;
        let wait = std::env::var("RACER_NET_FIELD_WAIT").ok().and_then(|v| v.trim().parse::<f64>().ok()).unwrap_or(20.0);
        let t = std::time::Instant::now();
        match racer_net::gather_joiners(port, &cfg, &mut b, expected, wait) {
            Ok(n) => eprintln!("racer: {n} of {expected} joiners named their cars in {:.1} s{}", t.elapsed().as_secs_f64(), if n < expected { " (a later joiner keeps its car unless the field or a human has it)" } else { "" }),
            Err(e) => eprintln!("racer: the joiners' cars: cannot listen on udp/{port}: {e}"),
        }
        let skip = b.skip();
        println!("net joiners' cars: {}", b.given.iter().map(|g| g.1.clone()).collect::<Vec<_>>().join(","));
        book = Some(b);
        skip
    } else { arg(&args, "--field-skip").map(|t| t.split(',').map(|x| x.trim().to_string()).filter(|x| !x.is_empty()).collect()).unwrap_or_default() };
    let opts = racer_session::SessionOpts { practice, qual: has("--qual") && !practice, practice_sec: practice_min.map(|m| 60.0 * m), ai_pct: num("--ai-pct"), aggression: num("--ai-aggr"), simple_ai,
        inc_limit: num("--inc-limit").map(|x| x as i64), inc_max: num("--inc-max").map(|x| x as i64), compat: Some(racer_race::Compat::default()), no_stall_start: has("--no-stall-start") || auto_starts_on_line(arg(&args, "--drive").as_deref(), smoke), wet: wet_level,
        radial55: set55 && tyre_radial, field_car: arg(&args, "--field-car"), field_skip: field_skip.clone(),
        pit_repairs: arg(&args, "--pit-repairs").map_or(Default::default(), |v| racer_race::pit::PitRepairs::parse(&v).unwrap_or_else(|| die(format!("--pit-repairs {v}: quick or realistic")))) };
    let t0 = std::time::Instant::now();
    let make = { let (data, pack_dir, glue_file, track, car, opts) = (data.clone(), pack_dir.clone(), glue_file.clone(), track.clone(), car.clone(), opts.clone());
        move || -> Result<racer_session::Session, String> {
            let mut s = match &pack_dir {
                Some(p) => racer_session::Session::free_from_pack_opts(&data, &tracks_dir(&data), p, &track, &car, opts.clone())?.0,
                None => racer_session::Session::from_data(&data, &tracks_dir(&data), &track, glue_file.as_deref(), &car, nai.unwrap_or(6), opts.clone())? };
            if !opts.practice { s.race.cfg.laps_r = laps; } s.rc.pk.race_laps = laps; Ok(s) } };
    match &pack_dir { Some(p) => eprintln!("start: pack {}", p.display()), None => {
        eprintln!("start: built from the game data");
        if skidpad { eprintln!("racer: the skidpad: a flat pad with measurement circles{}", if racer_session::skidpad::wall_on() { format!(", a wall round it at {} m (FIX R-9)", racer_session::skidpad::WALL_R) } else { ", no walls (RACER_SKIDPAD_NO_WALL)".into() }); } else {
        match &glue_file { Some(g) => eprintln!("racer: glue file {}", g.display()), None => eprintln!("racer: no {track}.glue: the rail boxes and drawn obstacles are absent from this track's physics") } } } }
    racer_launcher::startnote::note(racer_launcher::startnote::Stage::Loading, "building the race from the game data");
    let mut session = make().unwrap_or_else(|e| die(e));
    { let b = session.build_report(); if b.used { eprintln!("racer: cars built from the game data"); } else { eprintln!("racer: cars from the start pack ({})", b.note); } }
    let net = args.iter().any(|a| a == "--host" || a == "--join");
    let field_car = arg(&args, "--field-car").unwrap_or_else(|| car.clone());
    if net {
        use racer_session::netrace::NetOpts;
        let port_of = |t: &str| t.parse::<u16>().ok();
        let mut o = if let Some(h) = arg(&args, "--join") {
            let (host, port) = match h.rsplit_once(':') { Some((hh, pp)) if port_of(pp).is_some() => (hh.to_string(), port_of(pp).unwrap()), _ => (h.clone(), racer_net::DEFAULT_PORT) };
            NetOpts::join(&host, port)
        } else {
            NetOpts::host(args.iter().position(|a| a == "--host").and_then(|i| args.get(i + 1)).and_then(|t| port_of(t)).unwrap_or(racer_net::DEFAULT_PORT))
        };
        o.name = arg(&args, "--name").or_else(|| std::env::var("SGW_NAME").ok()).unwrap_or_default();
        o.password = arg(&args, "--password").or_else(|| std::env::var("JM_NET_PASSWORD").ok()).unwrap_or_default();
        o.build = racer_net::Config::from_env().build;
        o.seat_names = arg(&args, "--seat-names").map(|t| t.split(',').map(|x| x.trim().to_string()).collect()).unwrap_or_default();
        o.colour = arg(&args, "--colour").or_else(|| std::env::var("SGW_COLOUR").ok()).unwrap_or_default().trim().to_string();
        o.palette = iq_sgwplay::seats::PLAYER_COLOURS.iter().map(|c| c.0.to_string()).collect();
        o.car_type = if set55 { racer_build::field::ALL55.iter().position(|(k, _, _)| k.eq_ignore_ascii_case(&car)) } else { racer_build::field::ALL67.iter().position(|(c, _)| c.eq_ignore_ascii_case(&car)) }.unwrap_or(0) as u8;
        o.set_size = if set55 { racer_build::field::ALL55.len() } else { racer_build::field::ALL67.len() } as u8;
        o.watch = watching();
        if o.peer.is_none() {
            use racer_net::settings as rs;
            let mut st = rs::from_args(&args);
            rs::set(&mut st, "--track", Some(&track));
            rs::set(&mut st, "--set", Some(if set55 { "55" } else { "67" }));
            if set55 { rs::set(&mut st, "--tyre", Some(if tyre_radial { "radial" } else { "crossply" })); }
            rs::set(&mut st, "--laps", Some(&laps.to_string()));
            rs::set(&mut st, "--ai", Some(&session.ai.len().to_string()));
            rs::set(&mut st, "--field-car", Some(&field_car));
            if !field_skip.is_empty() { rs::set(&mut st, "--field-skip", Some(&field_skip.join(","))); }
            if let Some(mut b) = book.take() {
                let skip: Vec<&str> = field_skip.iter().map(|c| c.as_str()).collect();
                let fl = if set55 { racer_build::field::field55_skip(racer_build::field::car55_key(&field_car).unwrap_or(car.as_str()), &skip, session.ai.len()) } else { racer_build::field::field_skip(&field_car, &skip, session.ai.len()) };
                b.taken.extend(fl.iter().map(|e| e.0.to_string()));
                o.book = Some(b);
            }
            if !o.name.is_empty() { rs::set(&mut st, "--host-name", Some(&o.name)); }
            rs::set(&mut st, "--humans", Some(&racer_session::netrace::humans_of(&o.seat_names).to_string()));
            o.settings = rs::to_text(&st);
        }
        session.enable_net(o).unwrap_or_else(|e| die(e));
        if args.iter().any(|a| a == "--no-watchers") { if let Some(n) = session.net.as_mut() { n.link.watchers_ok = false; } }
        if watching() { eprintln!("racer: watching the host's race (C: the next car; Esc leaves)"); }
    }
    if let Some(n) = nai.filter(|_| pack_dir.is_some()) { if n != session.ai.len() { eprintln!("racer: --ai {n}: the start pack of {track} has a field of {} (the field is fixed by the car builds)", session.ai.len()); } }
    eprintln!("racer: session for {track}: {} AI cars, {} , built in {:.1} s", session.ai.len(),
        if practice { "practice".to_string() } else { format!("{laps} laps race{}", if session.race.cfg.do_qual { format!(" with qualifying ({:.0} s practice)", session.race.cfg.practice_sec) } else { String::new() }) }, t0.elapsed().as_secs_f32());
    if let Some(p) = opts.ai_pct { eprintln!("racer: AI strength {:.0} %: the field's engine scale {:.4}, its lap {:.1} s", SessionOpts::clamped_pct(p), session.field_engk(), session.field_lap); }
    let driver = match arg(&args, "--drive").as_deref() {
        None | Some("person") => Driver::Person,
        Some("auto") => Driver::Auto,
        Some(s) if s.starts_with("in:") => Driver::Recorded(Arc::new(racer_sim::trace::read(std::path::Path::new(&s[3..])).unwrap_or_else(|e| die(e)))),
        Some(s) => die(format!("--drive {s}: person, auto or in:<trace>")),
    };
    let person = matches!(driver, Driver::Person);
    let mut naxes = 0usize;
    let mut seat_joy: Option<racer_view::joydev::JoyDev> = None;
    let mut auto_label: Option<String> = None;
    let mut replay_label: Option<String> = None;
    let mut clutch_note: Option<String> = None;
    let input = if person && shots.is_empty() && !smoke {
        let dir = arg(&args, "--cal").or_else(|| std::env::var("RACER_CAL_DIR").ok()).map(PathBuf::from).unwrap_or_else(|| PathBuf::from("."));
        let paths = racer_launcher::calib::CalPaths { conf: dir.join("joystick.conf"), profile_dir: dir.join("joystick_profiles"), builtin_dir: dir.join("controller_profiles") };
        let preferred = racer_launcher::calib::load_meta(&paths.conf).get("device").cloned().unwrap_or_default();
        let seat_no: Option<usize> = arg(&args, "--seat").map(|t| t.trim().parse().unwrap_or_else(|_| die(format!("--seat {t}: a seat number (1 is the first)"))));
        let assigned = if arg(&args, "--device").is_none() && seat_no.is_none() {
            racer_launcher::controls::Binds::load(&racer_launcher::controls::conf_path(&dir)).filter(|b| !b.is_empty()).and_then(|b| {
                let j = racer_view::joydev::JoyDev::from_controls(std::path::Path::new("/dev/input"), b);
                if j.is_none() { eprintln!("racer: controls.conf names no controller that is plugged in: the calibration is used"); }
                j
            })
        } else { None };
        let joy = match arg(&args, "--device") {
            _ if assigned.is_some() => assigned,
            Some(id) => { let j = racer_view::joydev::JoyDev::pick_id(std::path::Path::new("/dev/input"), &id); if j.is_none() { eprintln!("racer: controller {id} is not present: the keyboard drives this seat"); } j }
            None if seat_no.is_some() => None,
            None => racer_view::joydev::JoyDev::pick(std::path::Path::new("/dev/input"), &preferred),
        };
        let paths = match (seat_no, &joy) { (Some(n), Some(j)) => paths.for_seat(n, &j.name), _ => paths };
        match joy {
            Some(j) => {
                let ratio: f64 = std::env::var("RACER_WHEEL_RATIO").ok().and_then(|s| s.parse().ok()).unwrap_or(racer_view::input::DEFAULT_STEER_RATIO);
                let (mut st, mut src) = if let Some((m, x)) = j.controls() {
                    let half = racer_view::input::wheel_half_range_deg(&j.steer_name, 0.0, std::path::Path::new("/sys/bus/hid/devices"), j.class == racer_view::input::DevClass::Wheel);
                    let mut st = racer_view::input::InputState::new(m, racer_view::input::WheelSteer::new(half, ratio), false);
                    st.device = j.name.clone();
                    st.extra = x;
                    (st, format!("the assigned controls (controls.conf) on {}", j.name))
                } else { racer_view::input::InputState::from_launcher(&paths, &j.name, j.class, &j.rest, &std::env::var("JR_DEFAULT_PROFILE_MATCH").unwrap_or_default(), ratio, std::path::Path::new("/sys/bus/hid/devices")) };
                if let Some(m) = j.pad_map().filter(|_| src.starts_with("built-in")) { st.map = m; src = format!("built-in gamepad map for \"{}\": left stick steers, right trigger throttle, left trigger brake, RB / LB shift, B clutch, Y automatic gearbox, A view, L3 / R3 look left / right (both: back), Start pause", j.name); }
                if j.class == racer_view::input::DevClass::Pad && j.controls().is_none() {
                    let m = &st.map;
                    let used = [m.up_btn, m.dn_btn, m.clutch_btn, m.autoshift_btn, m.fullscreen_btn, m.map_btn, m.aidrive_btn, m.pause_btn];
                    st.extra.view_btn = racer_launcher::controls::pad_view_button(&j.btn_codes).filter(|a| !used.contains(a)).unwrap_or(0);
                }
                if let Some(t) = racer_game::set_aside_held_clutch(&mut st, &j.rest) {
                    eprintln!("racer: {t}");
                    clutch_note = Some(t);
                }
                auto_label = (st.map.autoshift_btn >= 1).then(|| j.button_label(st.map.autoshift_btn));
                replay_label = (st.extra.replay_btn >= 1).then(|| j.button_label(st.extra.replay_btn));
                eprintln!("racer: controller {}: calibration {src} (cal folder {}, read only)", j.name, dir.display());
                naxes = j.naxes;
                if let Some(id) = arg(&args, "--device") { eprintln!("racer: this seat drives with {id} only"); }
                seat_joy = Some(j);
                Some(st)
            }
            None => { eprintln!("racer: no controller (cal folder {}, read only): keyboard (W/S pedals or up/down, A/D or arrows steer, E/Q shift, C clutch, G auto/manual, V view, , and . look left / right, both back)", dir.display()); Some(racer_view::input::InputState::keyboard()) }
        }
    } else { None };
    let cfg = Config { data_root: data, track, trace: PathBuf::new(), shots, out_dir: PathBuf::from(arg(&args, "--out").unwrap_or_else(|| ".".into())), size, objects: !args.iter().any(|a| a == "--no-objects"),
        live: true, start: 0.0, car: car.clone(), nai: if net { 0 } else { session.ai.len() }, hud_smoke: false, no_interp: args.iter().any(|a| a == "--no-interp"), cull: !args.iter().any(|a| a == "--no-cull"), show_fps: args.iter().any(|a| a == "--show-fps"), mirror_detail: arg(&args, "--mirror-detail").map_or(Default::default(), |v| racer_view::mirrordetail::MirrorDetail::parse(&v).unwrap_or_else(|| die(format!("--mirror-detail {v}: full, low or auto")))), head: racer_view::headtrack::HeadCfg::from_args(&args), msaa, label: player_label(&args, &car), colour: arg(&args, "--colour").or_else(|| std::env::var("SGW_COLOUR").ok()).and_then(|k| iq_sgwplay::seats::colour_rgb(&k)), fullscreen: has("--fullscreen"), monitor: arg(&args, "--monitor").map(|t| t.trim().parse::<usize>().unwrap_or_else(|_| die(format!("--monitor {t}: a monitor number (0 is the first)")))) };
    let sw = |k: &str| match arg(&args, k).map(|s| racer_game::fx::Switch::parse(&s)).transpose() { Ok(s) => s.unwrap_or(racer_game::fx::Switch::Auto), Err(e) => die(format!("{k} {e}")) };
    let sim_dir = std::env::var("SIM_RACING_DIR").ok().filter(|d| !d.is_empty()).map(PathBuf::from)
        .or_else(|| if person && cfg.shots.is_empty() && !smoke { Some(racer_launcher::paths::sim_racing_dir_proc()) } else { None });
    let fxo = racer_game::fx::FxOptions { sound: sw("--sound"), ffb: sw("--ffb"), offscreen: !cfg.shots.is_empty() || smoke, data_root: cfg.data_root.clone(), car: car.clone(), out_dir: sim_dir.clone() };
    let steer_with = seat_joy.as_ref().map(|j| if j.steer_name.is_empty() { j.name.clone() } else { j.steer_name.clone() }).unwrap_or_default();
    let rig = racer_game::fx::FxRig::build_for(&fxo, &session, person, &steer_with);
    if smoke {
        let mut ss = SessionSource::new(session, Driver::Auto); ss.fx = rig; ss.stream = racer_game::stream::Streamer::from_env(&cfg.track, &car); ss.aids_off = has("--aids-off");
        if std::env::var("RACER_SMOKE_REPLAY").is_ok_and(|v| v == "1") {
            ss.rec = sim_dir.clone().map(|d| racer_game::files::Recorder::new(d, &cfg.track, &car, racer_game::files::FileSwitches { drive_log: false, replay: true, result: false }, &ss.session, "auto")).map(|mut r| { r.colour = my_colour_key(&args); r });
        }
        if let Some(t) = car_note(&cfg.data_root) { eprintln!("racer: {t}"); ss.say_for(t, CAR_NOTE_TICKS); }
        let inp = racer_view::input::PlayerInput::default();
        use racer_view::live::WorldSource;
        let mut ok = true; let mut why = String::new(); let mut peak = 0.0f64;
        let steps: usize = std::env::var("RACER_SMOKE_STEPS").ok().and_then(|v| v.trim().parse().ok()).unwrap_or(300);
        for _ in 0..steps { let w = ss.step(&inp); if !(w.you.x.is_finite() && w.you.v.is_finite()) { ok = false; why = "non-finite car state".into(); break; } peak = peak.max(ss.session.player.car.v); if net { std::thread::sleep(std::time::Duration::from_millis(12)); } }
        if net { println!("hud note: {}", ss.brief_note().unwrap_or_default()); }
        if ok && net {
            let t = std::time::Instant::now();
            let mut seen: Option<std::time::Instant> = None;
            let hold = std::env::var("RACER_NET_SMOKE_HOLD").ok().and_then(|v| v.trim().parse::<f64>().ok()).unwrap_or(2.0);
            while t.elapsed().as_secs() < 40 && seen.map_or(true, |s| s.elapsed().as_secs_f64() < hold) {
                let w = ss.step(&inp); if !(w.you.x.is_finite() && w.you.v.is_finite()) { ok = false; why = "non-finite car state".into(); break; }
                peak = peak.max(ss.session.player.car.v);
                if seen.is_none() && ss.session.net_peers() > 0 { seen = Some(std::time::Instant::now()); }
                std::thread::sleep(std::time::Duration::from_millis(16));
            }
            let peers = ss.session.net_peers();
            println!("net peers {peers}");
            net_report(&ss.session);
            if let Some(a) = ss.aids.as_ref() { println!("net aids now: {}", a.strip_lines().join(" | ")); }
            for l in ss.aids_report().lines() { println!("net aids report: {l}"); }
            let linger = std::env::var("RACER_NET_SMOKE_LINGER").ok().and_then(|v| v.trim().parse::<f64>().ok()).unwrap_or(0.0);
            let t = std::time::Instant::now();
            while ok && t.elapsed().as_secs_f64() < linger { ss.step(&inp); std::thread::sleep(std::time::Duration::from_millis(16)); }
            if ok && peers == 0 { ok = false; why = "no other car was heard from over the network".into(); }
        }
        let v = peak.max(ss.session.player.car.v);
        if ok && !(v > 1.0) { ok = false; why = format!("the car did not move (v {v:.2} m/s after 5 s)"); }
        drop(ss);
        if ok { println!("smoke ok"); std::process::exit(0); }
        println!("smoke failed: {why}"); std::process::exit(1);
    }
    let stream_track = cfg.track.clone();
    let result_dir = sim_dir.clone().map(|d| (d, cfg.track.clone()));
    let files_sw = racer_game::files::FileSwitches { drive_log: !has("--no-drive-log"), replay: !has("--no-replay"), result: true };
    let recorder = sim_dir.filter(|_| files_sw.drive_log || files_sw.replay).map(|d| racer_game::files::Recorder::new(d, &cfg.track, &car, files_sw, &session, "auto")).map(|mut r| { r.colour = my_colour_key(&args); r });
    let moved_note = car_note(&cfg.data_root);
    let lights_window = cfg.shots.is_empty();
    racer_launcher::startnote::note(racer_launcher::startnote::Stage::Loading, "loading the track and the cars for the 3D view");
    match view::load(cfg) {
        Ok(mut l) => {
            if let Some(n) = session.net.as_ref() {
                let (nai, set, humans) = (session.ai.len(), n.opts.set_size as usize, n.humans());
                if let Err(e) = racer_view::netcars::extend(&mut l, &field_car, &field_skip, nai, racer_session::session::NET_SLOTS, humans, &|id, v| racer_session::session::net_variant_pose(nai, set, id, v)) { die(e) }
            }
            if net { let nai = session.ai.len(); let names = session.net_driver_names(); for (k, n) in names.iter().enumerate().skip(nai) { if let Some(d) = l.entrants.drivers.get_mut(k) { *d = n.clone(); } } }
            view::run_seat(l, Some(Box::new({ let mut ss = SessionSource::new(session, driver); ss.net = net; ss.aids_off = has("--aids-off"); ss.replay_button = replay_label.clone(); ss.auto_button = auto_label.clone().or_else(|| input.as_ref().filter(|i| i.map.autoshift_btn >= 1 && !i.nojoy).map(|i| format!("button {}", i.map.autoshift_btn)));
                let (start_auto, say) = racer_game::start_gearbox(std::env::var("ZAND_SHIFT").is_ok_and(|v| v == "manual"), input.as_ref(), naxes);
                ss.auto_clutch = racer_game::auto_clutch(input.as_ref(), naxes);
                let say = match (clutch_note, say) { (Some(c), Some(g)) => Some(format!("{c}.  {g}")), (c, g) => c.or(g) };
                let say = match (moved_note, say) { (Some(c), Some(g)) => Some(format!("{c}  {g}")), (c, g) => c.or(g) };
                if let Some(a) = racer_game::start_lights_for(person && lights_window, !practice && !skidpad && !opts.qual, ss.session.ai.len(), net) {
                    ss.session.set_start_lights(a); ss.start_lights = Some(a);
                    eprintln!("racer: start lights: {}", if a { "the race waits for a key (or a gear-shift button), then counts down 5 s" } else { "the countdown starts with the host's start" });
                }
                ss.auto = start_auto; if let Some(t) = say { eprintln!("racer: {t}"); ss.say_for(t, CAR_NOTE_TICKS.max(600)); } ss.rebuild = Some(Box::new(make)); ss.fx = rig; ss.result_dir = result_dir; ss.rec = recorder; ss.stream = racer_game::stream::Streamer::from_env(&stream_track, &car);
                if watching() { ss.watch = Some(racer_game::Watch { set55, ..Default::default() }); ss.result_dir = None; ss.stream = None; }
                racer_game::InstantReplay::new(ss) })), input, if person { Some(seat_joy) } else { None }) }
        Err(e) => { eprintln!("racer: {e}"); start_failed(&e); iq_common::logs::finish(); std::process::exit(1) }
    }
}

#[cfg(test)]
mod label_tests {
    use super::*;
    #[test]
    fn the_window_label_has_the_players_name() {
        let a = |v: &[&str]| v.iter().map(|s| s.to_string()).collect::<Vec<_>>();
        assert_eq!(player_label(&a(&["racer", "--name", "Ann"]), "Lotus"), "Ann: Lotus");
        assert_eq!(player_label(&a(&["racer", "--name", "Bo", "--colour", "sky"]), "Brabham"), "Bo: Brabham");
    }
}
