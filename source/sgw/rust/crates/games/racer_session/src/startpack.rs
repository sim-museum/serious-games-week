// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use std::path::{Path, PathBuf};

pub struct Pack { pub cfg_json: PathBuf, pub cars_json: PathBuf, pub trace: PathBuf, pub tab: Option<PathBuf>,
    pub glue: Option<PathBuf> }

pub fn default_dir(data_root: &Path) -> PathBuf {
    std::env::var("RACER_START_DIR").map(PathBuf::from).unwrap_or_else(|_| data_root.join("racer_start"))
}

pub fn find_glue(dir: &Path, track: &str) -> Option<PathBuf> {
    std::env::var("RACER_GLUE_DIR").ok().filter(|d| !d.is_empty()).map(|d| Path::new(&d).join(format!("{track}.glue"))).filter(|p| p.exists())
        .or_else(|| Some(dir.join(format!("{track}.glue"))).filter(|p| p.exists()))
}

pub fn open(dir: &Path, track: &str) -> Result<Pack, String> {
    let f = |s: &str| dir.join(format!("{track}.{s}"));
    let glue = std::env::var("RACER_GLUE_DIR").ok().filter(|d| !d.is_empty()).map(|d| Path::new(&d).join(format!("{track}.glue"))).filter(|p| p.exists())
        .or_else(|| Some(f("glue")).filter(|p| p.exists()));
    let p = Pack { cfg_json: f("cfg.json"), cars_json: f("cars.json"), trace: f("start.trace"), tab: Some(f("ground.tab")).filter(|p| p.exists()), glue };
    for x in [&p.cfg_json, &p.cars_json, &p.trace] { if !x.exists() { return Err(format!("start pack for {track}: {} is missing (RACER_START_DIR / --start names the folder)", x.display())); } }
    Ok(p)
}

pub fn trace_prefix(b: &[u8], n: usize) -> Result<Vec<u8>, String> {
    if !b.starts_with(b"JMTRACE1\n") { return Err("not a tick trace".into()); }
    let mut p = 9usize; let mut frames = 0usize;
    let i64_at = |p: usize| -> Option<i64> { b.get(p..p + 8).map(|s| i64::from_le_bytes(s.try_into().unwrap())) };
    while let Some(k) = i64_at(p) {
        if k == -1 { let len = i64_at(p + 8).ok_or("truncated")? as usize; p += 16 + len; continue; }
        if frames == n { break; }
        p += 8 + 8 * k as usize; frames += 1;
    }
    Ok(b[..p.min(b.len())].to_vec())
}

const TAB_KEEP: [&str; 19] = ["cfg", "objground", "objground.cell", "solids", "solidbox", "wallcfg", "contactcfg", "trk_sscale", "laplen", "aligned",
    "cw.cfg", "cw.seclen", "cw.cnt", "cw.strips", "cw.E", "obs.seg", "obs.kind", "obs.c", "obs.grid"];

pub fn make(trace: &Path, tab: Option<&Path>, glue: Option<&Path>, out: &Path, track: &str, frames: usize) -> Result<(), String> {
    std::fs::create_dir_all(out).map_err(|e| e.to_string())?;
    let stem = trace.with_extension("");
    let cp = |from: String, to: String| std::fs::copy(&from, out.join(&to)).map(|_| ()).map_err(|e| format!("{from}: {e}"));
    cp(format!("{}.trace.cfg.json", stem.display()), format!("{track}.cfg.json"))?;
    cp(format!("{}.trace.cars.json", stem.display()), format!("{track}.cars.json"))?;
    let b = std::fs::read(trace).map_err(|e| format!("{}: {e}", trace.display()))?;
    std::fs::write(out.join(format!("{track}.start.trace")), trace_prefix(&b, frames)?).map_err(|e| e.to_string())?;
    if let Some(g) = glue { std::fs::copy(g, out.join(format!("{track}.glue"))).map_err(|e| format!("{}: {e}", g.display()))?; }
    let Some(tab) = tab else { return Ok(()) };
    let t = racer_glue::tab::Tab::read(tab)?;
    let mut o = Vec::new();
    for k in TAB_KEEP.iter().filter(|k| **k != "aligned") {
        let Some(v) = t.0.get(*k) else { continue };
        o.extend((k.len() as u32).to_le_bytes()); o.extend(k.as_bytes()); o.extend((v.len() as u64).to_le_bytes());
        for x in v { o.extend(x.to_le_bytes()); }
    }
    std::fs::write(out.join(format!("{track}.ground.tab")), o).map_err(|e| e.to_string())
}
