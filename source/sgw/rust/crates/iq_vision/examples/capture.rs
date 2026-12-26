// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use iq_vision::camera::Camera;
use iq_vision::v4l2::{Request, V4l2Camera};
use std::io::Write;
use std::path::Path;
use std::time::{Duration, Instant};

const CONTROLS: &[(&str, u32)] = &[
    ("brightness", 0x0098_0900),
    ("contrast", 0x0098_0901),
    ("saturation", 0x0098_0902),
    ("white_balance_auto", 0x0098_090c),
    ("gain", 0x0098_0913),
    ("power_line_frequency", 0x0098_0918),
    ("white_balance_temperature", 0x0098_091a),
    ("sharpness", 0x0098_091b),
    ("backlight_compensation", 0x0098_091c),
    ("exposure_auto (0 auto,1 manual,3 aperture prio)", 0x009a_0901),
    ("exposure_absolute", 0x009a_0902),
    ("exposure_auto_priority", 0x009a_0903),
    ("focus_auto", 0x009a_090c),
    ("focus_absolute", 0x009a_090a),
];

fn read_controls(dev: &Path) -> String {
    let c = std::ffi::CString::new(dev.as_os_str().as_encoded_bytes()).unwrap();
    let fd = unsafe { libc::open(c.as_ptr(), libc::O_RDWR | libc::O_NONBLOCK | libc::O_CLOEXEC) };
    if fd < 0 {
        return format!("controls: cannot open ({})\n", std::io::Error::last_os_error());
    }
    let mut s = String::new();
    for &(name, id) in CONTROLS {
        let mut ctl: [u32; 2] = [id, 0];
        let r = unsafe { libc::ioctl(fd, 0xc008_561b_u64 as _, ctl.as_mut_ptr()) };
        if r < 0 {
            s += &format!("{name}: not offered\n");
        } else {
            s += &format!("{name}: {}\n", ctl[1] as i32);
        }
    }
    unsafe { libc::close(fd) };
    s
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let dev = Path::new(args.get(1).map(String::as_str).unwrap_or("/dev/video1")).to_path_buf();
    let out = Path::new(args.get(2).expect("out dir")).to_path_buf();
    let secs: f64 = args.get(3).and_then(|s| s.parse().ok()).unwrap_or(20.0);
    std::fs::create_dir_all(out.join("raw")).unwrap();
    let mut log = std::fs::File::create(out.join("camera.txt")).unwrap();
    writeln!(log, "device: {}\n--- controls before ---\n{}", dev.display(), read_controls(&dev)).unwrap();

    let mut cam = match V4l2Camera::open(&dev, &Request::default()) {
        Ok(c) => c,
        Err(e) => {
            writeln!(log, "open failed: {e:?}").unwrap();
            eprintln!("open failed: {e:?}");
            std::process::exit(1);
        }
    };
    let info = cam.info();
    writeln!(log, "format: {}x{} {:?}", info.width, info.height, info.format).unwrap();
    let t0 = Instant::now();
    let mut frames = Vec::new();
    let mut times = Vec::new();
    while t0.elapsed() < Duration::from_secs_f64(secs) {
        match cam.grab() {
            Ok(f) => {
                times.push(t0.elapsed().as_secs_f64());
                frames.push(f);
            }
            Err(e) => {
                writeln!(log, "grab error at {:.2}s: {e:?}", t0.elapsed().as_secs_f64()).unwrap();
            }
        }
    }
    let controls_during = read_controls(&dev);
    drop(cam);
    writeln!(log, "--- controls at end (camera streaming) ---\n{controls_during}").unwrap();
    let n = frames.len();
    let span = times.last().copied().unwrap_or(0.0) - times.first().copied().unwrap_or(0.0);
    writeln!(log, "frames: {n} in {span:.2}s = {:.2} fps", if span > 0.0 { (n as f64 - 1.0) / span } else { 0.0 }).unwrap();

    let ext = match info.format {
        iq_vision::PixelFormat::Mjpeg => "jpg",
        iq_vision::PixelFormat::Yuyv => "yuyv",
        iq_vision::PixelFormat::Rgb => "rgb",
    };
    let mut tl = String::new();
    for (i, (f, t)) in frames.iter().zip(&times).enumerate() {
        std::fs::write(out.join("raw").join(format!("f{i:04}.{ext}")), &f.data).unwrap();
        tl += &format!("{i} {t:.4}\n");
    }
    std::fs::write(out.join("raw/times.txt"), tl).unwrap();
    for k in 0..60usize {
        let i = k * n / 60;
        if k % 5 == 0 {
            if let Ok(rgb) = frames[i].to_rgb() {
                std::fs::write(out.join(format!("pick{k:02}_f{i:04}.png")), rgb.to_png()).unwrap();
            }
        }
    }
    eprintln!("done: {n} frames");
}
