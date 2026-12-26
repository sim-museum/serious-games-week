// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use crate::kind::DeviceKind;

fn role(k: DeviceKind) -> &'static str {
    match k {
        DeviceKind::Gamepad => "pad",
        DeviceKind::Wheel => "wheel",
        DeviceKind::FlightStick => "joystick",
        DeviceKind::Other => "other",
    }
}

pub fn all() -> String {
    let mut s = String::new();
    s += &format!("Game controllers ({}, {})\n", std::env::consts::OS, if crate::sdl::wanted() { "menus and games read SDL" } else if cfg!(windows) { "SGW_PADS=gilrs: menus read gilrs" } else { "menus read gilrs, sticks and wheels the event interface" });
    if cfg!(any(windows, target_os = "macos")) {
        s += &sdl_part();
        s += &ff_part();
    }
    if cfg!(windows) {
        s += &xinput_part();
    }
    s += &gilrs_part();
    if cfg!(target_os = "linux") {
        s += &evdev_part(std::path::Path::new("/dev/input"));
    }
    if cfg!(windows) {
        s += "Notes\n  Guide (the Xbox button) is not used by any game: Windows opens its Game Bar with it. To stop that: Settings, Gaming,\n  Xbox Game Bar, turn off \"Open Xbox Game Bar using this button on a controller\" (Windows 10: the check box \"Open Xbox\n  Game Bar using this button on a controller\").\n";
    }
    s
}

fn sdl_part() -> String {
    match crate::sdl::hub() {
        Some(h) => crate::sdl::report_devices(&h.status(), &h.devices()),
        None if !crate::sdl::wanted() => "SDL: not used (SGW_PADS=gilrs)\n".into(),
        None => format!("SDL: not available: {}\n", crate::sdl::failure().map(|f| f.backend).unwrap_or_default()),
    }
}

fn ff_part() -> String {
    match crate::sdl::hub() {
        Some(h) => {
            let (head, infos) = crate::sdl_win::ff_report(&h);
            let mut s = format!("Force feedback ({head})\n");
            if infos.is_empty() { s += "  no controller listed\n"; }
            for i in &infos { s += &i.lines(); }
            s
        }
        None => String::new(),
    }
}

pub fn ff_test(play: bool, say: &mut dyn FnMut(&str)) -> String {
    ff_test_with(play, None, say)
}

pub fn ff_test_with(play: bool, soak: Option<u64>, say: &mut dyn FnMut(&str)) -> String {
    let mut log = String::new();
    let mut out = |t: &str, log: &mut String| { say(t); log.push_str(t); log.push('\n'); };
    out(&format!("Force-feedback test ({}, release {})", std::env::consts::OS, iq_common::release::built()), &mut log);
    let Some(hub) = crate::sdl::hub() else {
        let why = if cfg!(windows) { crate::sdl::failure().map(|f| f.backend).unwrap_or_else(|| "SDL is not used (SGW_PADS=gilrs)".into()) } else { "this test is for Windows; Linux drives the wheel through its event node".into() };
        out(&format!("SDL: not available: {why}"), &mut log);
        return log;
    };
    out(&format!("SDL: {}  hints: {}", hub.status().backend, hub.status().hints), &mut log);
    for d in hub.devices() {
        out(&format!("  {}  \"{}\"  vid:pid {:04x}:{:04x}  type {}  axes {}  role {}  guid {}", d.id(), d.name, d.vendor, d.product, crate::sdl::type_word(d.sdl_type), d.naxes, d.role(), d.guid), &mut log);
    }
    let (head, infos) = crate::sdl_win::ff_report(&hub);
    out(&head, &mut log);
    for i in &infos { for l in i.lines().lines() { out(l, &mut log); } }
    let Some(wheel) = infos.iter().find(|i| i.wheel_force()) else {
        out("Result: no controller the racer can give force feedback to (it needs a constant force).", &mut log);
        if infos.iter().any(|i| i.driver == "HIDAPI") { out("A controller is read through HIDAPI: run 'sgw.exe ff-test' again with SGW_SDL_HIDAPI=0 set (set SGW_SDL_HIDAPI=0 in the same command window first).", &mut log); }
        return log;
    };
    out(&format!("Result: the racer can drive {} \"{}\".", wheel.id, wheel.name), &mut log);
    if let Some(secs) = soak {
        soak_test(&hub, &wheel.id, secs, &mut |t| out(t, &mut log));
        return log;
    }
    if !play {
        out("To feel the effects: sgw.exe ff-test --play (hold the wheel lightly; at most a quarter of full force).", &mut log);
        out("To check that the force stays on: sgw.exe ff-test --soak 120 (two minutes of a light force that turns over every 4 s).", &mut log);
        return log;
    }
    play_test(&hub, &wheel.id, wheel.supported, &mut |t| out(t, &mut log));
    log
}

#[cfg(windows)]
fn soak_test(hub: &std::sync::Arc<crate::sdl::Hub>, id: &str, secs: u64, out: &mut dyn FnMut(&str)) {
    use crate::haptic::{now_ms, FfPort};
    use std::time::{Duration, Instant};
    let mut w = match crate::sdl_win::ff_open(hub, id) { Ok(w) => w, Err(e) => { out(&format!("Could not start the effects: {e}")); return; } };
    let t = Instant::now();
    while w.status().driving.is_empty() && t.elapsed() < Duration::from_secs(3) { std::thread::sleep(Duration::from_millis(50)); }
    if w.status().driving.is_empty() { out(&format!("The wheel was not taken: {}", w.status().note)); return; }
    out(&format!("Soak: {secs} s of a light force (a fifth of full force) that turns over every 4 s. Hold the wheel lightly; press Ctrl+C to stop early."));
    std::thread::sleep(Duration::from_secs(2));
    w.set_autocenter(0);
    w.constant_on(true);
    let t0 = Instant::now();
    let mut seen = w.status().event_count;
    let mut next_diag = 10u64;
    while t0.elapsed().as_secs() < secs {
        let s = t0.elapsed().as_millis() as u64;
        w.set_level(if (s / 4000) % 2 == 0 { 6554 } else { -6554 });
        std::thread::sleep(Duration::from_millis(16));
        let st = w.status();
        for e in st.events_since(seen) { out(&format!("  event {e}")); }
        seen = st.event_count;
        if t0.elapsed().as_secs() >= next_diag { out(&format!("  {}", st.diag(now_ms()))); next_diag += 10; }
    }
    w.constant_on(false);
    let st = w.status();
    FfPort::close(&mut w);
    out(&format!("Soak done: {} level updates, {} error{}, recovered {} time{}, started again by the watchdog {} time{}; force off for {} in all.",
        st.updates, st.error_count, if st.error_count == 1 { "" } else { "s" }, st.recoveries, if st.recoveries == 1 { "" } else { "s" },
        st.restarts, if st.restarts == 1 { "" } else { "s" }, crate::haptic::secs(st.off_ms)));
    if st.error_count == 0 && st.restarts == 0 { out("Result: the wheel kept the force for the whole soak."); }
    else if st.driving.is_empty() && !st.events.is_empty() { out("Result: the wheel stopped answering and was not taken again. Send ff-test.txt to the developers."); }
    else { out(&format!("Result: the wheel stopped the force {} time{} and it came back each time (first: {}). Send ff-test.txt to the developers.",
        st.error_count + st.restarts as u64, if st.error_count + st.restarts as u64 == 1 { "" } else { "s" },
        st.events.iter().find(|e| e.contains("error") || e.contains("stopped the force")).cloned().unwrap_or_default())); }
}

#[cfg(not(windows))]
fn soak_test(_hub: &std::sync::Arc<crate::sdl::Hub>, _id: &str, _secs: u64, out: &mut dyn FnMut(&str)) {
    out("The soak is played on Windows only.");
}

#[cfg(windows)]
fn play_test(hub: &std::sync::Arc<crate::sdl::Hub>, id: &str, sup: u32, out: &mut dyn FnMut(&str)) {
    use crate::haptic::{Cond, FfPort};
    use std::time::{Duration, Instant};
    let mut w = match crate::sdl_win::ff_open(hub, id) { Ok(w) => w, Err(e) => { out(&format!("Could not start the effects: {e}")); return; } };
    let t = Instant::now();
    while w.status().driving.is_empty() && t.elapsed() < Duration::from_secs(3) { std::thread::sleep(Duration::from_millis(50)); }
    if w.status().driving.is_empty() { out(&format!("The wheel was not taken: {}", w.status().note)); return; }
    let num = crate::sdl::num_of(id).unwrap_or(usize::MAX);
    let x = |h: &crate::sdl::Hub| h.state(num).iter().find(|(t, c, _)| *t == crate::evdev::EV_ABS && *c == 0).map(|v| v.2).unwrap_or(0);
    out("Hold the wheel lightly at the centre. The test starts in 3 seconds.");
    std::thread::sleep(Duration::from_secs(3));
    w.set_autocenter(0);
    w.constant_on(true);
    let push = |w: &mut crate::haptic::FfWheel, level: i16, secs: f32| { let t = Instant::now(); while t.elapsed().as_secs_f32() < secs { w.set_level(level); std::thread::sleep(Duration::from_millis(50)); } w.set_level(0); };
    let q = 8192;
    out("Step 1 of 5: a push of a quarter force for 1.5 s. SDL's direction (the one the Linux build is written for): the wheel turns LEFT.");
    let x0 = x(hub); push(&mut w, q, 1.5); let d1 = x(hub) - x0;
    std::thread::sleep(Duration::from_millis(800));
    out("Step 2 of 5: the same push the other way: the wheel turns RIGHT.");
    let x0 = x(hub); push(&mut w, -q, 1.5); let d2 = x(hub) - x0;
    w.constant_on(false);
    let word = |d: i32| if d.abs() < 1500 { "hardly moved".to_string() } else if d < 0 { format!("turned left (axis {d:+})") } else { format!("turned right (axis {d:+})") };
    out(&format!("  measured: step 1 {}, step 2 {}", word(d1), word(d2)));
    if d1 <= -1500 && d2 >= 1500 { out("  direction: as on Linux (good)."); }
    else if d1 >= 1500 && d2 <= -1500 { out("  direction: REVERSED. Do not race with force feedback on; send ff-test.txt to the developers."); }
    else { out("  direction: not measured (the wheel was held, or no force arrived). Feel: step 1 should pull left, step 2 right."); }
    std::thread::sleep(Duration::from_millis(500));
    if sup & crate::haptic::SPRING != 0 {
        out("Step 3 of 5: a centring spring for 3 s: turn the wheel a little; it is pulled back to the centre.");
        w.set_condition(1, Cond::Spring, q, 0xffff); w.condition_on(1, true);
        std::thread::sleep(Duration::from_secs(3)); w.remove_condition(1);
    } else { out("Step 3 of 5: the wheel has no spring effect (skipped)."); }
    if sup & crate::haptic::DAMPER != 0 {
        out("Step 4 of 5: a damper for 3 s: the wheel feels heavy when you turn it.");
        w.set_condition(2, Cond::Damper, q, 0xffff); w.condition_on(2, true);
        std::thread::sleep(Duration::from_secs(3)); w.remove_condition(2);
    } else { out("Step 4 of 5: the wheel has no damper effect (skipped)."); }
    if sup & crate::haptic::SINE != 0 {
        out("Step 5 of 5: a light vibration for 1 s.");
        w.sine(60, 3000, 1000);
        std::thread::sleep(Duration::from_millis(1300));
    } else { out("Step 5 of 5: the wheel has no vibration effect (skipped)."); }
    let st = w.status();
    FfPort::close(&mut w);
    out(&format!("Done: every effect stopped, the wheel's own centring given back. Level updates sent {}, largest {} of 32767, errors: {}.",
        st.updates, st.max_sent, if st.errors.is_empty() { "none".to_string() } else { st.errors.join("; ") }));
}

#[cfg(not(windows))]
fn play_test(_hub: &std::sync::Arc<crate::sdl::Hub>, _id: &str, _sup: u32, out: &mut dyn FnMut(&str)) {
    out("The effects are played on Windows only.");
}

fn gilrs_part() -> String {
    let mut s = String::new();
    match gilrs::Gilrs::new() {
        Ok(mut g) => {
            let t = std::time::Instant::now();
            while t.elapsed() < std::time::Duration::from_millis(if cfg!(windows) { 600 } else { 100 }) {
                while g.next_event().is_some() {}
                std::thread::sleep(std::time::Duration::from_millis(20));
            }
            let list: Vec<_> = g.gamepads().filter(|(_, p)| p.is_connected()).collect();
            s += &format!("gilrs{}: {} device{}\n", if cfg!(windows) { " (Windows.Gaming.Input)" } else { "" }, list.len(), if list.len() == 1 { "" } else { "s" });
            for (id, p) in list {
                let d = crate::kind::DeviceDesc { name: p.name().into(), vendor: p.vendor_id(), product: p.product_id(), sdl_mapping: p.mapping_source() == gilrs::MappingSource::SdlMappings, ..Default::default() };
                s += &format!("  gilrs:{}  \"{}\"  vid:pid {:04x}:{:04x}  mapping {:?}  role {}\n", usize::from(id), p.name(), p.vendor_id().unwrap_or(0), p.product_id().unwrap_or(0), p.mapping_source(), role(crate::kind::classify(&d)));
            }
        }
        Err(e) => s += &format!("gilrs: does not start ({e}){}\n", if cfg!(windows) { " -- expected under Wine, which has no Windows.Gaming.Input" } else { "" }),
    }
    s
}

pub fn evdev_part(dir: &std::path::Path) -> String {
    let by_id = crate::evdev::by_id_ids(std::path::Path::new(crate::evdev::BY_ID_DIR));
    let devs = crate::evdev::scan_any(dir);
    let mut s = format!("event interface ({}): {} controller{}\n", dir.display(), devs.len(), if devs.len() == 1 { "" } else { "s" });
    for d in devs {
        let desc = d.caps.desc();
        s += &format!("  {}  \"{}\"  axes {} buttons {}  class {:?}  role {}\n", crate::evdev::seat_id(&d.path, &by_id), d.caps.name, d.caps.axes().len(), d.caps.buttons().len(), d.class, role(crate::kind::classify(&desc)));
    }
    s
}

#[cfg(windows)]
fn xinput_part() -> String {
    use std::ffi::{c_char, c_void};
    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn LoadLibraryW(name: *const u16) -> *mut c_void;
        fn GetProcAddress(module: *mut c_void, name: *const c_char) -> *mut c_void;
    }
    type GetCaps = unsafe extern "system" fn(u32, u32, *mut [u8; 20]) -> u32;
    let mut s = String::new();
    let m = ["xinput1_4.dll", "xinput9_1_0.dll", "xinput1_3.dll"].iter().find_map(|n| {
        let w: Vec<u16> = n.encode_utf16().chain(std::iter::once(0)).collect();
        let m = unsafe { LoadLibraryW(w.as_ptr()) };
        (!m.is_null()).then_some((m, *n))
    });
    let Some((m, name)) = m else { return "XInput: no xinput DLL\n".into() };
    let p = unsafe { GetProcAddress(m, c"XInputGetCapabilities".as_ptr()) };
    if p.is_null() {
        return format!("XInput ({name}): no XInputGetCapabilities\n");
    }
    let get: GetCaps = unsafe { std::mem::transmute::<*mut c_void, GetCaps>(p) };
    s += &format!("XInput ({name}):");
    let mut any = false;
    for i in 0..4u32 {
        let mut caps = [0u8; 20];
        if unsafe { get(i, 0, &mut caps) } == 0 {
            any = true;
            let sub = match caps[1] {
                1 => "gamepad",
                2 => "wheel",
                3 => "arcade stick",
                4 => "flight stick",
                5 => "dance pad",
                6 | 7 | 11 => "guitar",
                8 => "drum kit",
                19 => "arcade pad",
                _ => "other",
            };
            s += &format!(" slot {i}: {sub};");
        }
    }
    if !any {
        s += " no slot in use";
    }
    s + "\n"
}

#[cfg(not(windows))]
fn xinput_part() -> String {
    String::new()
}

#[cfg(test)]
mod tests {
    #[test]
    fn an_empty_event_folder_lists_nothing() {
        let d = std::env::temp_dir().join(format!("iqpad_report_{}", std::process::id()));
        std::fs::create_dir_all(&d).unwrap();
        assert_eq!(super::evdev_part(&d), format!("event interface ({}): 0 controllers\n", d.display()));
        std::fs::remove_dir_all(&d).unwrap();
    }
}
