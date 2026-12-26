// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use racer_launcher::evdev::{self, EvState, EVENT_BYTES};
use std::io::Read;
use std::os::unix::fs::OpenOptionsExt;

fn main() {
    let secs: f64 = std::env::args().nth(1).and_then(|s| s.parse().ok()).unwrap_or(3.0);
    let rec_dir = std::env::args().nth(2).map(std::path::PathBuf::from);
    let names = std::env::var("JOYPROBE_NAMES").is_ok_and(|v| v == "1");
    let devs = evdev::scan(std::path::Path::new("/dev/input"));
    println!("{} game controller(s) found", devs.len());
    let mut readers = vec![];
    for d in &devs {
        let c = &d.caps;
        println!("{}: class {:?}, {} axes (codes {:?}), {} buttons (first code {:?}), force feedback {}, name {}", d.path.display(), d.class, d.state.axes.len(),
            c.axes().iter().map(|a| (a.code, a.min, a.max)).collect::<Vec<_>>(), d.state.buttons.len(), c.buttons().first(), c.ff, if names { c.name.as_str() } else { "(hidden)" });
        let f = std::fs::OpenOptions::new().read(true).custom_flags(0o4000).open(&d.path).expect("open");
        readers.push((f, EvState::new(c), Vec::<u8>::new(), d.path.clone()));
    }
    let t0 = std::time::Instant::now();
    while t0.elapsed().as_secs_f64() < secs {
        for (f, st, rec, _) in readers.iter_mut() {
            let mut buf = [0u8; EVENT_BYTES * 64];
            while let Ok(n) = f.read(&mut buf) { if n == 0 { break; } rec.extend_from_slice(&buf[..n]); st.feed(&buf[..n]); }
        }
        std::thread::sleep(std::time::Duration::from_millis(10));
    }
    for (i, (_, st, rec, path)) in readers.iter().enumerate() {
        println!("{}: {} bytes = {} events in {secs} s; final axes {:?}; buttons down {:?}", path.display(), rec.len(), rec.len() / EVENT_BYTES,
            st.axes.iter().map(|a| (a * 1000.0).round() / 1000.0).collect::<Vec<_>>(), st.buttons.iter().enumerate().filter(|b| *b.1 != 0).map(|b| b.0 + 1).collect::<Vec<_>>());
        if let Some(d) = &rec_dir { let _ = std::fs::create_dir_all(d); let _ = std::fs::write(d.join(format!("{}.evrec", path.file_name().unwrap().to_string_lossy())), rec); }
        let _ = i;
    }
}
