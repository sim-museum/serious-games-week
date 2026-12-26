// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use std::io::Write;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use iq_pad::evdev::{by_id_ids, scale, seat_id, Evdev, EV_ABS, EV_KEY};

pub fn secs_arg(args: &[String]) -> Option<f64> {
    let i = args.iter().position(|a| a == "--probe-controllers")?;
    Some(args.get(i + 1).and_then(|s| s.parse::<f64>().ok()).filter(|s| s.is_finite() && *s >= 0.0).unwrap_or(10.0).min(3600.0))
}

fn kind(d: &Evdev) -> String {
    let owns = iq_pad::dev::evdev_owns(&d.caps);
    format!("{:?}{}", d.class, if owns { "" } else { " (gamepad: menus read it through gilrs)" }).to_lowercase()
}

pub fn describe(id: &str, d: &Evdev, out: &mut dyn Write) -> std::io::Result<()> {
    writeln!(out, "device {id}")?;
    writeln!(out, "  node {}  name \"{}\"  kind {}  force feedback {}", d.path.display(), d.caps.name, kind(d), if d.caps.ff { "yes" } else { "no" })?;
    let axes = d.caps.axes();
    writeln!(out, "  {} axes (the Calibrate wizard's numbering):", axes.len())?;
    for (i, a) in axes.iter().enumerate() {
        writeln!(out, "    axis {:>2}  code {:>3}  min {:>7}  max {:>7}  now {:>7} ({:+.2})", i + 1, a.code, a.min, a.max, a.value, scale(a.value, a.min, a.max))?;
    }
    let hats: Vec<String> = d.caps.abs.iter().filter(|a| !axes.contains(a)).map(|a| format!("code {} ({}..{}) now {}", a.code, a.min, a.max, a.value)).collect();
    if !hats.is_empty() {
        writeln!(out, "  hat: {}", hats.join(", "))?;
    }
    let btns = d.caps.buttons();
    writeln!(out, "  {} buttons (number, code, the launcher's menu name):", btns.len())?;
    let line: Vec<String> = btns.iter().enumerate().map(|(i, c)| format!("{}={}/{}{}", i + 1, c, iq_pad::dev::joy_button_name(1 << 16 | *c as u32), if d.state.buttons.get(i).is_some_and(|v| *v != 0) { "(held)" } else { "" })).collect();
    for chunk in line.chunks(8) {
        writeln!(out, "    {}", chunk.join("  "))?;
    }
    Ok(())
}

pub fn event_line(d: &Evdev, last: &mut Vec<Option<f64>>, ty: u16, code: u16, value: i32) -> Option<String> {
    match ty {
        EV_KEY => {
            let btns = d.caps.buttons();
            let n = btns.iter().position(|c| *c == code).map_or("-".into(), |i| (i + 1).to_string());
            Some(format!("button {n} (code {code}, menu name {}) {}", iq_pad::dev::joy_button_name(1 << 16 | code as u32), match value { 0 => "up", 1 => "down", _ => "repeat" }))
        }
        EV_ABS => {
            let axes = d.caps.axes();
            match axes.iter().position(|a| a.code == code) {
                Some(i) => {
                    let a = axes[i];
                    let v = scale(value, a.min, a.max);
                    if last.len() < axes.len() {
                        last.resize(axes.len(), None);
                    }
                    let end = v <= -0.999 || v >= 0.999;
                    if last[i].is_some_and(|p| (p - v).abs() < 0.02 && !(end && p != v)) {
                        return None;
                    }
                    last[i] = Some(v);
                    Some(format!("axis {} (code {code}) raw {value} -> {v:+.2}", i + 1))
                }
                None => Some(format!("hat code {code} -> {value}")),
            }
        }
        _ => None,
    }
}

pub fn watch(devs: &mut [(String, Evdev)], secs: f64, out: &mut dyn Write) -> std::io::Result<usize> {
    let t0 = Instant::now();
    let mut last: Vec<Vec<Option<f64>>> = vec![vec![]; devs.len()];
    let mut n = 0;
    loop {
        for (k, (id, d)) in devs.iter_mut().enumerate() {
            if d.dead {
                continue;
            }
            for (ty, code, value) in d.drain() {
                if let Some(l) = event_line(d, &mut last[k], ty, code, value) {
                    writeln!(out, "  {:6.2}s  {id}  {l}", t0.elapsed().as_secs_f64())?;
                    n += 1;
                }
            }
            if d.dead {
                writeln!(out, "  {:6.2}s  {id}  unplugged", t0.elapsed().as_secs_f64())?;
            }
        }
        out.flush()?;
        if t0.elapsed().as_secs_f64() >= secs {
            return Ok(n);
        }
        std::thread::sleep(Duration::from_millis(10));
    }
}

fn sys_name(node: &Path) -> String {
    let base = node.file_name().map(|f| f.to_string_lossy().into_owned()).unwrap_or_default();
    std::fs::read_to_string(format!("/sys/class/input/{base}/device/name")).map(|s| s.trim().to_string()).unwrap_or_default()
}

pub fn run(dir: &Path, by_id: &Path, secs: f64, out: &mut dyn Write) -> std::io::Result<()> {
    writeln!(out, "Sim Racing launcher: controller probe (read only; nothing is grabbed)")?;
    let ids = by_id_ids(by_id);
    let nodes: Vec<PathBuf> = iq_pad::evdev::nodes(dir);
    let mut devs: Vec<(String, Evdev)> = vec![];
    let mut others: Vec<String> = vec![];
    for n in &nodes {
        match Evdev::open(n) {
            Some(d) => devs.push((seat_id(n, &ids), d)),
            None => {
                let can_read = std::fs::File::open(n).is_ok();
                others.push(format!("  {}  \"{}\"  {}", n.display(), sys_name(n), if can_read { "not a game controller" } else { "cannot be read (permission)" }));
            }
        }
    }
    writeln!(out, "{} input devices, {} game controllers", nodes.len(), devs.len())?;
    for (id, d) in &devs {
        describe(id, d, out)?;
    }
    if !others.is_empty() {
        writeln!(out, "other input devices:")?;
        for o in &others {
            writeln!(out, "{o}")?;
        }
    }
    let pads = iq_pad::dev::PadSource::pads(&mut iq_pad::dev::GilrsPads::new());
    writeln!(out, "gilrs lists {} pad(s){}", pads.len(), if pads.is_empty() { String::new() } else { format!(": {}", pads.iter().map(|p| format!("{} \"{}\"", p.path, p.name)).collect::<Vec<_>>().join(", ")) })?;
    writeln!(out, "live events for {secs} s: move each axis end to end and press each button (Ctrl+C stops)")?;
    let n = watch(&mut devs, secs, out)?;
    writeln!(out, "{n} event lines; probe done")?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use iq_pad::evdev::{event_bytes, AbsAxis, Caps};
    use std::io::{Cursor, Read};

    struct Once(Cursor<Vec<u8>>);
    impl Read for Once {
        fn read(&mut self, b: &mut [u8]) -> std::io::Result<usize> {
            match self.0.read(b)? { 0 => Err(std::io::ErrorKind::WouldBlock.into()), n => Ok(n) }
        }
    }

    #[test]
    fn the_probe_lists_a_wheel_and_its_live_events() {
        let ax = |code, value| AbsAxis { code, min: 0, max: 1023, value };
        let caps = Caps { name: "Test wheel".into(), abs: vec![ax(0, 512), ax(1, 1023), ax(2, 1023), ax(5, 1023), AbsAxis { code: 16, min: -1, max: 1, value: 0 }], keys: (0x120..0x12d).collect(), ff: true };
        let mut bytes = vec![];
        for e in [event_bytes(EV_ABS, 5, 1023), event_bytes(EV_ABS, 5, 600), event_bytes(EV_ABS, 5, 0), event_bytes(EV_KEY, 0x120, 1), event_bytes(EV_KEY, 0x120, 0)] {
            bytes.extend_from_slice(&e);
        }
        let d = Evdev::from_reader(Path::new("/dev/input/event7"), caps, Box::new(Once(Cursor::new(bytes)))).unwrap();
        let mut out = vec![];
        describe("evdev:wheel", &d, &mut out).unwrap();
        let mut devs = vec![("evdev:wheel".to_string(), d)];
        assert_eq!(watch(&mut devs, 0.0, &mut out).unwrap(), 5);
        let t = String::from_utf8(out).unwrap();
        for want in ["kind wheel", "force feedback yes", "4 axes", "axis  4  code   5  min       0  max    1023  now    1023 (+1.00)", "hat: code 16", "13 buttons", "1=288/a", "2=289/b", "axis 4 (code 5) raw 0 -> -1.00", "button 1 (code 288, menu name a) down", "button 1 (code 288, menu name a) up"] {
            assert!(t.contains(want), "{want:?} missing from\n{t}");
        }
    }

    #[test]
    fn the_seconds_argument() {
        let a = |v: &[&str]| secs_arg(&v.iter().map(|s| s.to_string()).collect::<Vec<_>>());
        assert_eq!(a(&["x"]), None);
        assert_eq!(a(&["x", "--probe-controllers"]), Some(10.0));
        assert_eq!(a(&["x", "--probe-controllers", "3"]), Some(3.0));
        assert_eq!(a(&["x", "--probe-controllers", "soon"]), Some(10.0));
    }
}
