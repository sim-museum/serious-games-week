// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use std::path::{Path, PathBuf};

const TRACKS: [&str; 6] = ["monza", "nurburg", "spa67", "watglen", "zandvort", "skidpad"];
const SHOTS: &str = "3:1:chase;3:1:chase_left:left;3:1:chase_right:right;3:1:chase_back:back;3:0:cockpit;3:tv:tv";
const NAMES: [&str; 6] = ["chase", "chase_left", "chase_right", "chase_back", "cockpit", "tv"];
const MIN_VOTES: usize = 32;
const MIN_SPAN: f32 = 120.0;

fn home() -> PathBuf { PathBuf::from(std::env::var("HOME").unwrap_or_else(|_| ".".into())) }

struct Pic { w: usize, h: usize, px: Vec<[f32; 3]> }

fn read_png(p: &Path) -> Pic {
    let dec = png::Decoder::new(std::io::BufReader::new(std::fs::File::open(p).unwrap()));
    let mut r = dec.read_info().unwrap();
    let mut buf = vec![0; r.output_buffer_size().unwrap()];
    let info = r.next_frame(&mut buf).unwrap();
    let ch = match info.color_type { png::ColorType::Rgba => 4, png::ColorType::Rgb => 3, c => panic!("{c:?}") };
    let (w, h) = (info.width as usize, info.height as usize);
    let px = (0..w * h).map(|i| [buf[i * ch] as f32 / 255.0, buf[i * ch + 1] as f32 / 255.0, buf[i * ch + 2] as f32 / 255.0]).collect();
    Pic { w, h, px }
}

fn candidates(p: &Pic) -> Vec<(f32, f32)> {
    let (w, h) = (p.w, p.h);
    let top = (0.27 * h as f32) as usize + 2;
    let lum: Vec<f32> = p.px.iter().map(|c| (c[0] + c[1] + c[2]) / 3.0).collect();
    let sky: Vec<bool> = p.px.iter().zip(&lum).map(|(c, l)| {
        let sat = c[0].max(c[1]).max(c[2]) - c[0].min(c[1]).min(c[2]);
        *l > 0.5 && (sat < 0.12 || (c[2] > c[0] && c[2] > c[1] - 0.02))
    }).collect();
    let mut ext = vec![false; w * h];
    for x in 0..w {
        let mut run = 0;
        for y in top..h { if sky[y * w + x] { run = 0 } else { run += 1; if run >= 4 { break; } } ext[y * w + x] = true; }
    }
    let mut out = Vec::new();
    for y in top.max(4)..h - 4 {
        for x in 4..w - 4 {
            if !ext[y * w + x] { continue; }
            let c = lum[y * w + x];
            let hit = [(0isize, 1isize), (1, 0)].iter().any(|&(dx, dy)| {
                let at = |k: isize| ((y as isize + k * dy) as usize) * w + (x as isize + k * dx) as usize;
                let ks = [-4isize, -2, 2, 4];
                if !ks.iter().all(|k| sky[at(*k)]) { return false; }
                let v: Vec<f32> = ks.iter().map(|k| lum[at(*k)]).collect();
                let (lo, hi) = v.iter().fold((f32::MAX, f32::MIN), |a, b| (a.0.min(*b), a.1.max(*b)));
                hi - lo < 0.04 && (c - v.iter().sum::<f32>() / 4.0).abs() > 0.03
            });
            if hit { out.push((x as f32, y as f32)); }
        }
    }
    let mut grid = vec![false; w * h];
    for &(x, y) in &out { grid[y as usize * w + x as usize] = true; }
    out.retain(|&(x, y)| {
        let (x, y) = (x as usize, y as usize);
        let n: usize = (y.saturating_sub(4)..(y + 5).min(h)).map(|yy| (x.saturating_sub(4)..(x + 5).min(w)).filter(|xx| grid[yy * w + xx]).count()).sum();
        n <= 7
    });
    out
}

fn lines(cs: &[(f32, f32)]) -> Vec<(i32, i64, usize, f32)> {
    let mut found: Vec<(i32, i64, usize, f32)> = Vec::new();
    if cs.len() < MIN_VOTES { return found; }
    for deg in -89..=90 {
        let t = (deg as f32).to_radians();
        let (s, c) = t.sin_cos();
        let mut by: std::collections::HashMap<i64, Vec<f32>> = Default::default();
        for &(x, y) in cs { by.entry((x * s - y * c).round() as i64).or_default().push(x * c + y * s); }
        for (r, mut al) in by {
            if al.len() < MIN_VOTES { continue; }
            al.sort_by(|a, b| a.partial_cmp(b).unwrap());
            let mut start = 0;
            for i in 1..=al.len() {
                if i == al.len() || al[i] - al[i - 1] > 25.0 {
                    let span = al[i - 1] - al[start];
                    if i - start >= MIN_VOTES && span >= MIN_SPAN { found.push((deg, r, i - start, span)); }
                    start = i;
                }
            }
        }
    }
    found.sort_by(|a, b| b.2.cmp(&a.2));
    let mut out: Vec<(i32, i64, usize, f32)> = Vec::new();
    for f in found { if !out.iter().any(|g| (f.0 - g.0).abs() <= 3 && (f.1 - g.1).abs() <= 4) { out.push(f); } }
    out
}

fn shoot(bin: &str, data: &Path, track: &str, out: &Path, old: bool) {
    let _ = std::fs::remove_dir_all(out);
    std::fs::create_dir_all(out).unwrap();
    let mut cmd = std::process::Command::new(bin);
    cmd.args(["--data", data.to_str().unwrap(), "--track", track, "--ai", "2", "--drive", "auto", "--size", "1280x720", "--shots", SHOTS, "--out", out.to_str().unwrap(),
              "--seat-dir", out.join("seat").to_str().unwrap()])
        .env("RACER_TEST_PADS", out.join("nopads")).env("SIM_RACING_DIR", out.join("seat"));
    std::fs::write(out.join("nopads"), b"").unwrap();
    if old { cmd.env("RV_SEAM_CLAMP", "0"); }
    let r = cmd.output().expect("run racer");
    assert!(r.status.success(), "racer {track}: {:?}\n{}", r.status.code(), String::from_utf8_lossy(&r.stderr).lines().rev().take(15).collect::<Vec<_>>().join("\n"));
}

#[test]
fn no_dashed_lines_in_any_tracks_sky() {
    let data = std::env::var("RACER_DATA").map(PathBuf::from).unwrap_or_else(|_| home().join("sgw/SAT/jrpkg/data/gamedata"));
    if !data.join("tracks").is_dir() { eprintln!("no game data: skipped"); return; }
    let bin = std::env::var("RACER_BIN").unwrap_or_else(|_| env!("CARGO_BIN_EXE_racer").to_string());
    let tracks: Vec<String> = std::env::var("SAT_SEAM_TRACKS").map(|v| v.split(',').map(|s| s.trim().to_string()).filter(|s| !s.is_empty()).collect())
        .unwrap_or_else(|_| TRACKS.iter().map(|s| s.to_string()).collect());
    let root = std::env::temp_dir().join(format!("racer_sky_seams_{}", std::process::id()));
    let keep = std::env::var("SEAM_SHOTS").ok().map(PathBuf::from);
    let mut bad = Vec::new();
    for t in &tracks {
        let out = root.join(t);
        shoot(&bin, &data, t, &out, false);
        for n in NAMES {
            let p = out.join(format!("{n}.png"));
            assert!(p.is_file(), "{t}: {n}.png");
            let l = lines(&candidates(&read_png(&p)));
            eprintln!("{t} {n}: {} dashed line(s) {:?}", l.len(), &l[..l.len().min(3)]);
            if !l.is_empty() { bad.push(format!("{t} {n}: {:?}", &l[..l.len().min(3)])); }
            if let Some(k) = &keep { let _ = std::fs::create_dir_all(k); let _ = std::fs::copy(&p, k.join(format!("{t}_{n}.png"))); }
        }
    }
    if tracks.iter().any(|t| t == "watglen") {
        let out = root.join("watglen_old");
        shoot(&bin, &data, "watglen", &out, true);
        let found: usize = NAMES.iter().map(|n| lines(&candidates(&read_png(&out.join(format!("{n}.png"))))).len()).sum();
        if let Some(k) = &keep { let _ = std::fs::copy(out.join("chase.png"), k.join("watglen_chase_old_sampling.png")); }
        assert!(found >= 4, "the old sampling's seams at Watkins Glen are found: {found} lines");
    }
    let _ = std::fs::remove_dir_all(&root);
    assert!(bad.is_empty(), "dashed lines in the sky:\n{}", bad.join("\n"));
}
