// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use std::path::{Path, PathBuf};
use std::time::Duration;

fn is_exec(p: &Path) -> bool {
    iq_common::platform::is_executable(p)
}

fn size_of(p: &Path) -> String {
    match std::fs::metadata(p) {
        Ok(m) => format!("{} MB", m.len() / 1_000_000),
        Err(_) => "?".into(),
    }
}

fn mark(ok: bool) -> &'static str {
    if ok { "found  " } else { "MISSING" }
}

fn line(out: &mut String, ok: bool, what: &str, p: &Path) {
    out.push_str(&format!("  {} {what}: {}\n", mark(ok), p.display()));
}

pub fn kramnik_engine_dir(root: &Path) -> PathBuf {
    root.join("WED").join("kramnikChess").join("engine")
}

#[cfg(not(unix))]
pub fn opencl_devices() -> Result<usize, String> {
    Err("not counted on Windows (Go's KataGo and Kramnik Chess's lc0 test their OpenCL builds once instead)".into())
}

#[cfg(unix)]
pub fn opencl_devices() -> Result<usize, String> {
    use std::ffi::{CString, c_void};
    unsafe {
        let name = CString::new(if cfg!(target_vendor = "apple") { "/System/Library/Frameworks/OpenCL.framework/OpenCL" } else { "libOpenCL.so.1" }).unwrap();
        let lib = libc::dlopen(name.as_ptr(), libc::RTLD_NOW);
        if lib.is_null() {
            return Err("libOpenCL.so.1 not installed".into());
        }
        let sym = |n: &str| {
            let c = CString::new(n).unwrap();
            libc::dlsym(lib, c.as_ptr())
        };
        let (gp, gd) = (sym("clGetPlatformIDs"), sym("clGetDeviceIDs"));
        if gp.is_null() || gd.is_null() {
            return Err("libOpenCL.so.1 has no entry points".into());
        }
        let get_platforms: extern "C" fn(u32, *mut *mut c_void, *mut u32) -> i32 = std::mem::transmute(gp);
        let get_devices: extern "C" fn(*mut c_void, u64, u32, *mut *mut c_void, *mut u32) -> i32 = std::mem::transmute(gd);
        let mut n = 0u32;
        if get_platforms(0, std::ptr::null_mut(), &mut n) != 0 || n == 0 {
            return Ok(0);
        }
        let mut plats = vec![std::ptr::null_mut::<c_void>(); n as usize];
        get_platforms(n, plats.as_mut_ptr(), std::ptr::null_mut());
        let mut total = 0usize;
        for p in plats {
            let mut d = 0u32;
            if get_devices(p, 0xFFFF_FFFF, 0, std::ptr::null_mut(), &mut d) == 0 {
                total += d as usize;
            }
        }
        Ok(total)
    }
}

fn engines(out: &mut String, root: Option<&Path>) {
    out.push_str("Engines\n");
    let Some(root) = root else {
        out.push_str("  suite folder not found (set SGW_ROOT): engines not searched\n");
        return;
    };
    out.push_str(&format!("  suite folder: {}\n", root.display()));
    let ed = kramnik_engine_dir(root);
    let fs = std::env::var_os("KRAMNIK_ENGINE").map(PathBuf::from).unwrap_or_else(|| ed.join(iq_common::platform::exe_name("fairy-stockfish-kramnik")));
    line(out, is_exec(&fs), "fairy-stockfish-kramnik", &fs);
    line(out, ed.join("kramnik.ini").is_file(), "variant file kramnik.ini", &ed.join("kramnik.ini"));
    for (name, what) in [("lc0-kramnik", "lc0 CPU build"), ("lc0-kramnik-gpu", "lc0 CUDA build"), ("lc0-kramnik-opencl", "lc0 OpenCL build")] {
        if cfg!(any(windows, target_os = "macos")) && name == "lc0-kramnik-gpu" {
            continue;
        }
        let b = ed.join(iq_common::platform::exe_name(name));
        line(out, is_exec(&b), what, &b);
    }
    let nets = std::fs::read_dir(ed.join("nets")).map(|r| r.flatten().count()).unwrap_or(0);
    out.push_str(&format!("  {} lc0 networks in {}\n", nets, ed.join("nets").display()));
    let kd = root.join("THU").join("katago");
    let kexe = iq_common::platform::exe_name("katago");
    let cpu = root.join("THU").join("katago-cpu").join(&kexe);
    let opencl = [kd.join("katago.AppDir").join("AppRun"), kd.join(&kexe)].into_iter().find(|p| p.exists());
    line(out, is_exec(&cpu), "KataGo CPU build", &cpu);
    #[cfg(windows)]
    {
        let slow = root.join("THU").join("katago-cpu").join("katago-noavx2.exe");
        line(out, is_exec(&slow), "KataGo CPU build without AVX2", &slow);
    }
    match &opencl {
        Some(p) => line(out, is_exec(p), "KataGo OpenCL build", p),
        None => line(out, false, "KataGo OpenCL build", &kd.join(&kexe)),
    }
    for f in ["main_model.bin.gz", "b18c384nbt-humanv0.bin.gz", "analysis_example.cfg"] {
        let p = kd.join(f);
        out.push_str(&format!("  {} KataGo {f}: {}{}\n", mark(p.is_file()), p.display(), if p.is_file() { format!(" ({})", size_of(&p)) } else { String::new() }));
    }
    match crate::bridge::find_biq() {
        Some(p) => line(out, true, "Bridge (FRI: sgw bridge runs biq)", &p),
        None => out.push_str("  MISSING Bridge (biq next to sgw, or FRI/bridgeIQ/rust/target/release/biq)\n"),
    }
    let sims: Vec<String> = crate::spawn::flight_sims().iter().map(|(f, p)| format!("{} ({})", f.name, p.display())).collect();
    out.push_str(&format!("  Flight Sim: {}\n", if sims.is_empty() { "no flight sim found".to_string() } else { sims.join("; ") }));
    for word in ["ultimate", "racing"] {
        let p = crate::spawn::program(word).expect("in spawn::PROGRAMS");
        match crate::spawn::find(p) {
            Some(path) => line(out, true, &format!("{} (sgw {word} runs {})", p.game, p.bin), &path),
            None => out.push_str(&format!("  not yet: {} ({} not found; the day script starts the older build)\n", p.game, p.bin)),
        }
    }
    let day = root.join("bin").join("sgw-day");
    line(out, is_exec(&day), "sgw-day (TUE, SAT; FRI Python fallback)", &day);
}

fn gpus(out: &mut String) {
    out.push_str("GPU and OpenCL\n");
    let v = iq_engine::lc0::gpu_vendors();
    out.push_str(&format!("  display cards: {}\n", if v.is_empty() { "none found".into() } else { v.iter().cloned().collect::<Vec<_>>().join(", ") }));
    let radeon = v.contains("amd");
    if radeon && std::env::var_os("RUSTICL_ENABLE").is_none() {
        unsafe { std::env::set_var("RUSTICL_ENABLE", "radeonsi") };
        out.push_str("  RUSTICL_ENABLE=radeonsi assumed (the games set it for an AMD card)\n");
    }
    #[cfg(windows)]
    {
        let dll = go_ui::gpu::opencl_dll();
        line(out, dll.is_file(), "OpenCL driver", &dll);
        out.push_str(&go_ui::gpu::doctor_text());
        return;
    }
    #[allow(unreachable_code)]
    match opencl_devices() {
        Ok(n) => out.push_str(&format!("  OpenCL devices: {n}{}\n", if n == 0 { " (KataGo falls back to the CPU build)" } else { "" })),
        Err(e) => out.push_str(&format!("  OpenCL devices: 0 ({e}; KataGo uses the CPU build)\n")),
    }
}

fn pads(out: &mut String) {
    use iq_sgwplay::pads::{GilrsPads, PadSource};
    out.push_str("Input pads\n");
    let mut g = GilrsPads::new();
    let devices = g.devices();
    let list = g.pads();
    pad_lines(out, &devices, &list);
    if cfg!(any(windows, target_os = "macos")) {
        out.push_str(&iq_pad::report::all());
    }
}

pub fn pads_cmd(args: &[String]) -> i32 {
    unsafe { std::env::set_var("SGW_PADS_BACKGROUND", "1") };
    let text = iq_pad::report::all();
    print!("{text}");
    if let Some(home) = std::env::var_os("HOME").filter(|h| !h.is_empty()) {
        let f = std::path::Path::new(&home).join("sgw").join("pads.txt");
        if std::fs::create_dir_all(f.parent().unwrap()).and_then(|_| std::fs::write(&f, &text)).is_ok() {
            println!("(saved as {})", f.display());
        }
    }
    if args.first().map(String::as_str) == Some("--watch") {
        use iq_sgwplay::pads::PadSource;
        let secs: u64 = args.get(1).and_then(|s| s.parse().ok()).unwrap_or(20);
        println!("Press buttons, move sticks, turn the wheel: every press is printed for {secs} s (Guide prints nothing on Windows).");
        let mut src = iq_sgwplay::pads::GilrsPads::new().with_non_pads();
        let names: std::collections::HashMap<String, String> = src.pads().into_iter().map(|p| (p.path, p.name)).collect();
        let t = std::time::Instant::now();
        while t.elapsed() < Duration::from_secs(secs) {
            for e in src.poll(std::time::Instant::now()) {
                if !e.repeat && e.stick().is_none() {
                    println!("  {:>6.2} s  {} [{}]: {}", t.elapsed().as_secs_f32(), names.get(&e.pad).map_or("?", String::as_str), e.pad, e.name);
                }
            }
            std::thread::sleep(Duration::from_millis(15));
        }
    }
    0
}

pub fn ff_test_cmd(args: &[String]) -> i32 {
    if args.iter().any(|a| a == "--flight") {
        let play = args.iter().any(|a| a == "--play");
        unsafe {
            std::env::set_var("BOB_FF_TEST", if play { "play" } else { "1" });
            std::env::set_var("SGW_BOB_DIRECT", "1");
        }
        return crate::spawn::run_bob(&[]);
    }
    unsafe { std::env::set_var("SGW_PADS_BACKGROUND", "1") };
    let play = args.iter().any(|a| a == "--play");
    let soak = args.iter().position(|a| a == "--soak").map(|i| args.get(i + 1).and_then(|v| v.parse::<u64>().ok()).unwrap_or(120).clamp(10, 3600));
    let text = iq_pad::report::ff_test_with(play, soak, &mut |l| println!("{l}"));
    let name = "ff-test.txt";
    let exe_dir = std::env::current_exe().ok().and_then(|e| e.parent().map(std::path::Path::to_path_buf));
    let saved = exe_dir.into_iter().chain(std::iter::once(std::env::temp_dir())).map(|d| d.join(name)).find(|p| std::fs::write(p, &text).is_ok());
    match saved { Some(p) => println!("(saved as {})", p.display()), None => println!("(could not save {name})") }
    0
}

fn pad_lines(out: &mut String, devices: &[(iq_sgwplay::pads::PadInfo, iq_pad::kind::DeviceKind)], list: &[iq_sgwplay::pads::PadInfo]) {
    if devices.is_empty() {
        out.push_str("  none plugged in\n");
    }
    for (p, k) in devices {
        match list.iter().position(|x| x.path == p.path) {
            Some(i) => out.push_str(&format!("  {} [{}]\n", iq_sgwplay::pads::label(i, list), p.path)),
            None => {
                let games: Vec<&str> = (0..crate::week::WEEK.len())
                    .filter_map(|i| crate::suite_lobby::rules_for(i).filter(|r| iq_pad::kind::offered(*k, r.controllers)).map(|r| crate::week::WEEK[i].title()))
                    .collect();
                let seat = if games.is_empty() { "no game's seat".to_string() } else { format!("a seat in {}", games.join(", ")) };
                out.push_str(&format!("  {} [{}]: {}; {}\n", iq_sgwplay::pads::clean_name(&p.name), p.path, k.label(), seat))
            }
        }
    }
}

fn matchmaker(out: &mut String) {
    out.push_str("Matchmaker\n");
    let Some(url) = crate::client::matchmaker_url() else {
        out.push_str("  no URL configured (SGW_URL or ~/.config/sgw/url)\n");
        return;
    };
    out.push_str(&format!("  URL: {url}\n"));
    if !url.starts_with("http://") {
        out.push_str("  not probed (only http:// is probed)\n");
        return;
    }
    let t = std::time::Instant::now();
    match crate::client::http_get(&url, "/api/today?utc_offset_min=0", Duration::from_secs(2)) {
        Ok((code, _)) => out.push_str(&format!("  reachable: GET answered {code} in {} ms\n", t.elapsed().as_millis())),
        Err(e) => out.push_str(&format!("  NOT reachable within 2 s: {e}\n")),
    }
}

fn disk(out: &mut String) {
    out.push_str("Disk\n");
    let mut seen = Vec::new();
    for p in ["/".to_string(), std::env::var("HOME").unwrap_or_default()] {
        if p.is_empty() {
            continue;
        }
        let Ok(c) = std::ffi::CString::new(p.clone()) else { continue };
        #[cfg(not(unix))]
        let free: Option<u64> = {
            let _ = c;
            None
        };
        #[cfg(unix)]
        let free = unsafe {
            let mut s: libc::statvfs = std::mem::zeroed();
            (libc::statvfs(c.as_ptr(), &mut s) == 0).then(|| (s.f_bavail as u64) * (s.f_frsize as u64))
        };
        if let Some(f) = free {
            if seen.contains(&f) && p != "/" {
                continue;
            }
            seen.push(f);
            out.push_str(&format!("  {p}: {:.1} GB free\n", f as f64 / 1e9));
        }
    }
}

pub fn report() -> String {
    let mut out = String::from("Serious Games Week: doctor\n");
    let root = crate::week::current_root();
    engines(&mut out, root.as_deref());
    out.push_str(&crate::datapack::status_lines());
    gpus(&mut out);
    pads(&mut out);
    matchmaker(&mut out);
    disk(&mut out);
    out
}

pub fn run() -> i32 {
    print!("{}", report());
    0
}

#[cfg(test)]
mod tests {
    use iq_pad::kind::{classify, DeviceDesc, DeviceKind};
    use iq_sgwplay::pads::PadInfo;

    #[test]
    fn a_flight_stick_is_listed_as_not_a_pad() {
        let stick = DeviceDesc { name: "Logitech Logitech Extreme 3D".into(), vendor: Some(0x046d), product: Some(0xc215), axes: vec![0, 1, 5, 6, 16, 17], buttons: (0x120..0x12c).collect(), sdl_mapping: false };
        let pad = PadInfo { path: "gilrs:0".into(), name: "Microsoft X-Box 360 pad".into() };
        let devices = vec![(pad.clone(), DeviceKind::Gamepad), (PadInfo { path: "gilrs:1".into(), name: stick.name.clone() }, classify(&stick))];
        let mut out = String::new();
        super::pad_lines(&mut out, &devices, &[pad]);
        assert_eq!(out, "  Microsoft X-Box 360 pad [gilrs:0]\n  Logitech Extreme 3D [gilrs:1]: flight stick (not a pad); a seat in Sim Racing, Combat Flight Sim 1940\n");
        let mut none = String::new();
        super::pad_lines(&mut none, &[], &[]);
        assert_eq!(none, "  none plugged in\n");
    }
}
