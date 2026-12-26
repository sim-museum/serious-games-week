// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use std::io::Write;
use std::path::{Path, PathBuf};

use crate::dashmodel::DashModel;

pub fn fmt_g5(x: f64) -> String {
    if x.is_nan() {
        return "nan".into();
    }
    if x.is_infinite() {
        return if x < 0.0 { "-inf".into() } else { "inf".into() };
    }
    if x == 0.0 {
        return if x.is_sign_negative() { "-0".into() } else { "0".into() };
    }
    let e = format!("{:.4e}", x);
    let (mant, ex) = e.split_once('e').unwrap();
    let ex: i32 = ex.parse().unwrap();
    let strip = |s: &str| -> String { if s.contains('.') { s.trim_end_matches('0').trim_end_matches('.').to_string() } else { s.to_string() } };
    if !(-4..5).contains(&ex) {
        format!("{}e{}{:02}", strip(mant), if ex < 0 { '-' } else { '+' }, ex.abs())
    } else {
        strip(&format!("{:.*}", (4 - ex).max(0) as usize, x))
    }
}

fn f3(x: f64) -> String {
    if x.is_nan() { "nan".into() } else { format!("{x:.3}") }
}

#[cfg(unix)]
pub fn stamp(fmt: &str) -> String {
    unsafe {
        let t = libc::time(std::ptr::null_mut());
        let mut tm: libc::tm = std::mem::zeroed();
        libc::localtime_r(&t, &mut tm);
        let mut buf = [0u8; 64];
        let cf = std::ffi::CString::new(fmt).unwrap();
        let n = libc::strftime(buf.as_mut_ptr() as *mut libc::c_char, buf.len(), cf.as_ptr(), &tm);
        String::from_utf8_lossy(&buf[..n]).into_owned()
    }
}

#[cfg(not(unix))]
pub fn stamp(fmt: &str) -> String {
    let [y, mo, d, h, mi, s] = iq_common::localtime::local_now();
    fmt.replace("%Y", &format!("{y:04}"))
        .replace("%m", &format!("{mo:02}"))
        .replace("%d", &format!("{d:02}"))
        .replace("%H", &format!("{h:02}"))
        .replace("%M", &format!("{mi:02}"))
        .replace("%S", &format!("{s:02}"))
}

#[derive(Default)]
pub struct TelemetryLog {
    pub logdir: PathBuf,
    f: Option<std::io::BufWriter<std::fs::File>>,
    pub path: Option<PathBuf>,
    names: Vec<String>,
    laps_written: usize,
}

impl TelemetryLog {
    pub fn new(logdir: &Path) -> TelemetryLog {
        TelemetryLog { logdir: logdir.to_path_buf(), ..Default::default() }
    }
    pub fn active(&self) -> bool {
        self.f.is_some()
    }

    pub fn start(&mut self, m: &DashModel) -> std::io::Result<()> {
        std::fs::create_dir_all(&self.logdir)?;
        let trk = if m.track.is_empty() { "track".to_string() } else { m.track.replace(' ', "_") };
        let path = self.logdir.join(format!("telemetry_{trk}_{}.csv", stamp("%Y%m%d_%H%M%S")));
        let mut f = std::io::BufWriter::new(std::fs::File::create(&path)?);
        self.names = m.names.clone();
        writeln!(f, "# Sim Racing telemetry log  track={}  car={}  setup={}", m.track, m.car, m.setup)?;
        writeln!(f, "{}", self.names.join(","))?;
        self.f = Some(f);
        self.path = Some(path);
        self.laps_written = m.lap_times.len();
        Ok(())
    }

    pub fn sample(&mut self, m: &DashModel) {
        let Some(f) = self.f.as_mut() else { return };
        if m.names.is_empty() {
            return;
        }
        if m.names != self.names {
            self.names = m.names.clone();
            let _ = writeln!(f, "{}", self.names.join(","));
        }
        let row: Vec<String> = self.names.iter().map(|k| fmt_g5(m.g(k))).collect();
        let _ = writeln!(f, "{}", row.join(","));
    }

    pub fn stop(&mut self, m: &DashModel) -> Option<PathBuf> {
        let mut f = self.f.take()?;
        let _ = f.flush();
        drop(f);
        let path = self.path.clone()?;
        let laps = &m.lap_times[self.laps_written.min(m.lap_times.len())..];
        let lp = path.with_file_name(format!("{}_laps.txt", path.file_stem().unwrap().to_string_lossy()));
        let mut g = String::new();
        g += &format!("[{}]\n", stamp("%d/%m/%Y %H:%M:%S"));
        g += &format!("Track={}\nCar={}\nSetupName={}\n", m.track, m.car, m.setup);
        let fpl = m.fuel_per_lap();
        g += &if fpl.is_finite() { format!("AvgFuelByLap={fpl:.2}\n") } else { "AvgFuelByLap=-1\n".into() };
        for (lap, lt, secs) in laps {
            g += &format!("lap{lap}={};{}\n", f3(*lt), secs.iter().map(|s| if s.is_finite() { f3(*s) } else { "-1".into() }).collect::<Vec<_>>().join(";"));
        }
        let _ = std::fs::write(&lp, g);
        Some(path)
    }
}

#[cfg(test)]
mod tests {
    use super::fmt_g5;
    #[test]
    fn g5_matches_python() {
        for (x, s) in [(0.0, "0"), (1.0, "1"), (0.5, "0.5"), (123.456, "123.46"), (12345.6, "12346"), (123456.0, "1.2346e+05"), (0.0001234, "0.0001234"), (0.00001234, "1.234e-05"), (-3.14159265, "-3.1416"), (99999.5, "1e+05"), (1e20, "1e+20"), (f64::NAN, "nan"), (9.99999, "10")] {
            assert_eq!(fmt_g5(x), s, "{x}");
        }
    }
}
