// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use racer_session::{ground::{Ground, Tape}, startpack, Session, SessionConfig, TraceFeed};
use racer_sim::{trace, world::Input};
use std::path::{Path, PathBuf};
use std::sync::Arc;

fn main() {
    let a: Vec<String> = std::env::args().collect();
    let get = |k: &str| a.iter().position(|x| x == k).and_then(|i| a.get(i + 1)).cloned();
    let Some(data) = get("--data").or_else(|| std::env::var("RACER_DATA").ok()) else { eprintln!("racer_session_run: give the game data root with --data <dir> or RACER_DATA"); std::process::exit(2) };
    let data = PathBuf::from(data);
    let track = get("--track").unwrap_or_else(|| "monza".into());
    let laps: Option<i64> = get("--laps").and_then(|s| s.parse().ok());
    let frames_cap: usize = get("--frames").and_then(|s| s.parse().ok()).unwrap_or(40000);
    let out = get("--out").unwrap_or_else(|| "racer_session.result".into());
    let replay = get("--replay").map(PathBuf::from);
    let tracks = if data.join("tracks").is_dir() { data.join("tracks") } else { data.clone() };
    let die = |e: String| -> ! { eprintln!("{e}"); std::process::exit(2) };
    let (mut s, frames, ginput) = if let Some(tr) = &replay {
        let stem = tr.with_extension("");
        let frames = Arc::new(trace::read(tr).unwrap_or_else(|e| die(e)));
        let tape = Tape::load(&stem.with_extension("gtape")).unwrap_or_else(|e| die(e));
        let cfg = SessionConfig { cfg_json: PathBuf::from(format!("{}.trace.cfg.json", stem.display())), cars_json: PathBuf::from(format!("{}.trace.cars.json", stem.display())),
            track: track.clone(), ground: Box::new(tape) as Box<dyn Ground>, feed: Some(TraceFeed { frames: frames.clone() }), dt: 0.016666666666666666, free: false, args_from_trace: true, walls_from_trace: true, glue_solids: false, build: None, sw: racer_session::Switches::from_env() };
        (Session::new(cfg, &data).unwrap_or_else(|e| die(e)), frames.clone(), Some(frames))
    } else {
        let dir = get("--start").map(PathBuf::from).unwrap_or_else(|| startpack::default_dir(&data));
        let nai: Option<usize> = get("--ai").and_then(|s| s.parse().ok());
        let set55 = get("--set").is_some_and(|s| s == "55") || racer_build::field::car55_key(&get("--car").unwrap_or_default()).is_some();
        let car = get("--car").unwrap_or_else(|| if set55 { "55s0".into() } else { "Lotus".into() });
        let wet_level: u8 = get("--wet").and_then(|s| s.trim().parse().ok()).unwrap_or(1).clamp(1, 7);
        let pack = if set55 || wet_level > 1 || a.iter().any(|x| x == "--no-pack") || nai.is_some_and(|n| n != 6) { None } else { startpack::open(&dir, &track).ok() };
        match pack {
            Some(_) => { let (s, frames) = Session::free_from_pack_car(&data, &tracks, &dir, &track, &car).unwrap_or_else(|e| die(e)); (s, frames, None) }
            None => {
                let glue = startpack::find_glue(&dir, &track);
                if glue.is_none() { eprintln!("note: no {track}.glue (RACER_GLUE_DIR / --start): no rail boxes or drawn obstacles"); }
                let s = Session::from_data(&data, &tracks, &track, glue.as_deref(), &car, nai.unwrap_or(6).min(if set55 { racer_build::field::MAX_AI_55 } else { 6 }), racer_session::SessionOpts { practice: a.iter().any(|x| x == "--practice"), ai_pct: get("--pct").and_then(|s| s.parse().ok()), no_stall_start: std::env::var("RACER_STALL_START").is_err(), wet: wet_level, radial55: racer_session::opts::radial55_from_tyre(get("--tyre").as_deref()).unwrap_or_else(|e| die(e)), ..Default::default() }).unwrap_or_else(|e| die(e));
                eprintln!("built from the game data alone (no start pack)");
                (s, Arc::new(Vec::new()), None)
            }
        }
    };
    if std::env::var("RACER_PIT_LOG").is_ok_and(|v| v != "0") { for l in &s.pitx.lines { eprintln!("  [pit start] {l}"); } }
    let replay = replay.is_some();
    let net_on = a.iter().any(|x| x == "--host" || x == "--join");
    if net_on {
        let port_of = |t: &str| t.parse::<u16>().ok();
        let mut o = if let Some(h) = get("--join") {
            let (host, port) = match h.rsplit_once(':') { Some((hh, pp)) if port_of(pp).is_some() => (hh.to_string(), port_of(pp).unwrap()), _ => (h.clone(), racer_net::DEFAULT_PORT) };
            racer_session::netrace::NetOpts::join(&host, port)
        } else {
            let port = a.iter().position(|x| x == "--host").and_then(|i| a.get(i + 1)).and_then(|t| port_of(t)).unwrap_or(racer_net::DEFAULT_PORT);
            racer_session::netrace::NetOpts::host(port)
        };
        o.name = get("--name").or_else(|| std::env::var("SGW_NAME").ok()).unwrap_or_default();
        o.password = get("--password").or_else(|| std::env::var("JM_NET_PASSWORD").ok()).unwrap_or_default();
        o.build = racer_net::Config::from_env().build;
        o.seat_names = get("--seat-names").map(|t| t.split(',').map(|x| x.trim().to_string()).collect()).unwrap_or_default();
        if let Some(h) = get("--hz").and_then(|t| t.parse().ok()) { o.hz = h; }
        s.enable_net(o).unwrap_or_else(|e| die(e));
    }
    if let Some(l) = laps { s.race.cfg.laps_r = l; s.rc.pk.race_laps = l; }
    let names = s.names();
    let mut runlog = std::env::var("RACER_RUN_LOG").ok().and_then(|p| std::fs::File::create(p).ok());
    let cmp = std::env::var("RACER_COMPARE_TRACE").ok().and_then(|p| trace::read(Path::new(&p)).ok());
    let mut cmp_first: [Option<(usize, f64)>; 3] = [None, None, None];
    let mut done_at: Option<usize> = None;
    let mut n = 0usize;
    let t0 = std::time::Instant::now();
    let mut hlog = std::env::var("RACER_HEIGHT_LOG").ok().and_then(|p| std::fs::File::create(p).ok());
    let mut netlog = std::env::var("RACER_NET_LOG").ok().and_then(|p| std::fs::File::create(p).ok());
    let mut done_wall: Option<std::time::Instant> = None;
    while (s.next_frame() < frames.len() || !replay) && n < frames_cap {
        let k = s.next_frame();
        if net_on {
            let due = t0 + std::time::Duration::from_secs_f64(n as f64 / 60.0);
            let now = std::time::Instant::now(); if due > now { std::thread::sleep(due - now); }
        }
        let inp = match &ginput {
            Some(fr) => { let f = &fr[k]; let g = |nm: &str| f.get(nm).unwrap_or(0.0);
                Input { throttle: g("in.throttle"), brake: g("in.brake"), steer: g("in.steer"), clutch: g("in.clutch"), shift_up: g("in.shift_up") != 0.0,
                        shift_down: g("in.shift_down") != 0.0, autoshift: g("in.autoshift") != 0.0 } }
            None => s.autodrive_next(),
        };
        if let Ok(r) = std::env::var("RACER_AD_DBG") { if let Some((a, b)) = r.split_once(':') { let (a, b): (f64, f64) = (a.parse().unwrap_or(0.0), b.parse().unwrap_or(0.0));
            let tt = s.player.car.t; if tt >= a && tt <= b && n % 6 == 0 { let c = &s.player.car; let (ss, lane) = racer_session::proj::project(&s.cline, c.x, c.z, None);
                eprintln!("  dbg t {tt:.2} s {ss:.1} lane {lane:.2} v {:.1} th {:.3} yaw {:.3} x {:.1} z {:.1} | thr {:.2} brk {:.2} st {:.2} | adline {}", c.v, c.theta, s.player.yaw(), c.x, c.z, inp.throttle, inp.brake, inp.steer, s.ad_line.is_some()); } } }
        if std::env::var("RACER_RUN_TRACE").is_ok() && n % 60 == 0 && n <= 1200 { eprintln!("  input {k}: thr {:.3} brk {:.3} st {:.3} gear {} go {}", inp.throttle, inp.brake, inp.steer, s.gear(), s.race.go); }
        s.step(&inp);
        if let Some(f) = hlog.as_mut() { use std::io::Write; let c = &s.player.car;
            let _ = writeln!(f, "{:.4} {:.3} {:.3} {:.3} {:.4} {:.4} {:.4} {:.4} {:.4} {:.4} {:.4} {:.4} {:.4} {:.4} {:.4} {:.3} {:.5}", c.t, s.race.s_prev, c.x, c.z, c.y, c.zref, c.zr_prev[0], c.zr_prev[1], c.zr_prev[2], c.zr_prev[3], c.rh[0], c.rh[1], c.rh[2], c.rh[3], c.heave, c.v, c.theta); }
        if let Some(f) = runlog.as_mut() { if n % 60 == 0 {
            use std::io::Write;
            let w = &s.world;
            let mut l = format!("{:.1} you lap {} s {:.0} v {:.1} x {:.0} z {:.0} wr {}", s.player.car.t, s.race.laps, s.race.s_prev, s.player.car.v, s.player.car.x, s.player.car.z, s.wreck.active as u8);
            for (i, a) in w.ai.iter().enumerate() { l += &format!(" | ai{} lap {} s {:.0} v {:.1}", i + 1, a.lap, a.s, a.v); }
            if let Some(nr) = &s.net { for d in &nr.drawn { l += &format!(" | net{} x {:.1} z {:.1} v {:.1}", d.id, d.x, d.z, d.v); } l += &format!(" | rx {} hits {}", nr.link.rx, nr.hits);
                let ex = |k: &str| w.extra.iter().find(|(n, _)| n == k).map(|e| e.1);
                let nst = ex("rc.cfg.nai").map_or(0, |v| v as usize + 1);
                l += " | stand"; for k in 1..=nst { if let (Some(i), Some(p)) = (ex(&format!("rc.stand_id_{k}")), ex(&format!("rc.stand_pp_{k}"))) { l += &format!(" {}:{:.2}", i as i64, p); } } }
            let _ = writeln!(f, "{l}");
        } }
        if let Some(tr) = &cmp { if k < tr.len() {
            let f = &tr[k]; let d = (s.player.car.x - f.get("you.x").unwrap_or(f64::NAN)).abs().max((s.player.car.z - f.get("you.z").unwrap_or(f64::NAN)).abs());
            for (i, lim) in [1e-9, 1e-3, 0.5].into_iter().enumerate() { if cmp_first[i].is_none() && d > lim { cmp_first[i] = Some((k, d)); } }
        } }
        if let (Some(f), Some(nr)) = (netlog.as_mut(), &s.net) { if n % 6 == 0 {
            use std::io::Write;
            let c = &s.player.car;
            let mut l = format!("{:.3} t {:.2} self {:.2} {:.2} {:.2} rx {}", nr.link.now(), c.t, c.x, c.z, c.v, nr.link.rx);
            for d in &nr.drawn { l += &format!(" | {} {:.2} {:.2}", d.id, d.x, d.z); }
            let _ = writeln!(f, "{l}");
        } }
        n += 1;
        if s.race.done && done_at.is_none() { done_at = Some(k); }
        if net_on {
            if s.race.done && done_wall.is_none() { done_wall = Some(std::time::Instant::now()); }
            if let Some(w) = done_wall { let all = s.net.as_ref().map_or(true, |x| x.all_done()); if (all && w.elapsed().as_secs_f64() > 2.0) || w.elapsed().as_secs_f64() > 150.0 { break; } }
        } else if let Some(d) = done_at { if k > d + 600 { break; } }
        if n % 5000 == 0 || (std::env::var("RACER_RUN_TRACE").is_ok() && n % 30 == 0 && n <= 600) { eprintln!("frame {k}: t {:.1} laps {} v {:.1} m/s gear {} rpm {:.0} x {:.1} z {:.1}", s.player.car.t, s.race.laps, s.player.car.v, s.player.car.gear, s.player.car.rpm, s.player.car.x, s.player.car.z); }
    }
    if cmp.is_some() { eprintln!("vs the trace: first frame where your position differs by more than 1e-9 m / 1 mm / 0.5 m: {:?}", cmp_first); }
    if let Some(nr) = &s.net { eprintln!("net: id {} sent {} packets, received {} (dropped {}, version skew {}), {} contact frames with remote cars, closest approach {:.2} m", nr.my_id(), nr.sent, nr.link.rx, nr.link.dropped, nr.link.skew, nr.hits, nr.dmin); }
    if std::env::var("RACER_PIT_LOG").is_ok_and(|v| v != "0") { for (i, a) in &s.ledger.abs { eprintln!("  [ledger] AI {i}: {:.1} m/s absorbed, {} hits", a.0.sqrt(), a.1); } }
    if s.ad_recoveries > 0 { eprintln!("the autodriver recovered its car {} times", s.ad_recoveries); }
    let t = s.player.car.t;
    eprintln!("{n} frames in {:.1} s of wall time ({:.2} ms a frame, sim step only)", t0.elapsed().as_secs_f64(), 1000.0 * t0.elapsed().as_secs_f64() / n.max(1) as f64);
    let ri = s.race.finish.clone().or_else(|| s.race.left(t));
    match ri {
        Some(ri) => {
            let text = s.result_text(&track).unwrap_or_default();
            let _ = &ri;
            std::fs::write(&out, &text).unwrap_or_else(|e| die(format!("{out}: {e}")));
            print!("{text}");
            eprintln!("{n} frames ({:.1} s of race time), result written to {out}", t);
        }
        None => eprintln!("{n} frames: the session had no race to classify (phase {}, go {})", s.race.phase, s.race.go),
    }
    let _: &Path = Path::new(".");
}
