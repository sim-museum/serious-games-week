// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use racer_session::Session;
use racer_sim::world::Input;
use racer_telem::{drive, ld::LdMeta};
use std::path::{Path, PathBuf};

const STEER_RATIO: f64 = 10.0;
const MAXSTEER: f64 = 0.30;
const WHEEL_LOCK_DEG: f64 = 420.0;
pub const REPLAY_FPS: f64 = 15.0;
const TYRE_CH: [&str; 5] = ["fx", "fy", "gx", "gy", "xi"];
const WHEELS: [&str; 4] = ["FL", "FR", "RL", "RR"];

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FileSwitches { pub drive_log: bool, pub replay: bool, pub result: bool }
impl Default for FileSwitches { fn default() -> Self { FileSwitches { drive_log: true, replay: true, result: true } } }

pub fn track_key(folder: &str) -> &str { match folder { "zandvort" => "zandvoort", "nurburg" => "nurburgring", "spa67" => "spa", t => t } }
pub fn venue(folder: &str) -> String { match track_key(folder) { "nurburgring" => "nurburgring nordschleife".into(), t => t.to_string() } }
pub fn rec_car(car: &str) -> String { if car.eq_ignore_ascii_case("lotus") { "lotus49".into() } else { car.to_lowercase().chars().filter(|c| c.is_ascii_alphanumeric()).collect() } }

pub fn stamp() -> (String, String, String) {
    #[cfg(unix)]
    let (y, mo, d, h, mi, s) = {
        let t = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs() as libc::time_t).unwrap_or(0);
        let mut tm: libc::tm = unsafe { std::mem::zeroed() };
        unsafe { libc::localtime_r(&t, &mut tm); }
        (tm.tm_year + 1900, tm.tm_mon + 1, tm.tm_mday, tm.tm_hour, tm.tm_min, tm.tm_sec)
    };
    #[cfg(not(unix))]
    let [y, mo, d, h, mi, s] = iq_common::localtime::local_now();
    (format!("{y:04}-{mo:02}-{d:02} {h:02}-{mi:02}-{s:02}"), format!("{d:02}/{mo:02}/{y:04}"), format!("{h:02}:{mi:02}:{s:02}"))
}

fn unused_base(dir: &Path, stem: &str, ext: &str) -> PathBuf {
    let mut f = dir.join(format!("{stem}{ext}")); let mut n = 2;
    while f.exists() { f = dir.join(format!("{stem} ({n}){ext}")); n += 1; }
    f
}

pub fn tele_player_names() -> Vec<String> {
    let mut v: Vec<String> = ["lap", "lapdist", "speed", "throttle", "brake", "steer", "clutch", "gear", "rpm", "lateral", "ontrack", "race"].iter().map(|s| s.to_string()).collect();
    for w in WHEELS { for q in TYRE_CH { v.push(format!("{q}_{w}")); } }
    v.extend(["pitch", "roll", "body", "prog"].iter().map(|s| s.to_string()));
    for q in ["ts", "tc"] { for w in WHEELS { for z in ["i", "m", "o"] { v.push(format!("{q}_{w}_{z}")); } } }
    v.push("skid".into());
    v.push(AUTOSHIFT_CH.into());
    v.extend(WHEELS.map(|w| format!("{TYRE_STATE_CH}_{w}")));
    v.extend([WATER_CH, OIL_CH].map(String::from));
    v.extend(WHEELS.map(|w| format!("{PATCH_K_CH}_{w}")));
    v
}
pub const PATCH_K_CH: &str = "patch_k";
pub const TYRE_STATE_CH: &str = "tyre_state";
pub const WATER_CH: &str = "water_c";
pub const OIL_CH: &str = "oil_c";
pub const AUTOSHIFT_CH: &str = "autoshift";
pub fn tele_ai_names() -> Vec<String> { ["s", "speed", "lap", "lane", "pitch", "roll", "skid", AUTOSHIFT_CH].iter().map(|s| s.to_string()).collect() }

pub fn skid_code(q: Option<&[f64; 4]>) -> f32 {
    q.map_or(0.0, |q| (0..4).map(|w| (((q[w] * 15.0).round_ties_even() as i64) << (4 * w)) as f64).sum::<f64>() as f32)
}

fn jstr(x: &str) -> String { format!("\"{}\"", x.replace('\\', "\\\\").replace('"', "\\\"")) }
fn jarr(v: &[String]) -> String { format!("[{}]", v.iter().map(|s| jstr(s)).collect::<Vec<_>>().join(",")) }
fn r1(x: f64) -> f64 { (x * 10.0).round_ties_even() / 10.0 }

pub fn tyre_label(car: &str, radial55: bool) -> &'static str {
    if car.to_ascii_lowercase().starts_with("55") && racer_build::field::car55_key(car).is_some() && !radial55 { "period accurate" } else { "modern" }
}

#[cfg(test)]
mod tyre_label_tests {
    use super::tyre_label;
    #[test]
    fn the_label_names_the_tyre_used() {
        assert_eq!(tyre_label("55s5", false), "period accurate");
        assert_eq!(tyre_label("55s5", true), "modern");
        assert_eq!(tyre_label("Lotus", false), "modern");
        assert_eq!(tyre_label("Brabham", true), "modern");
    }
}

pub struct Recorder {
    dir: PathBuf, track: String, car: String, pub sw: FileSwitches, nai: usize, names: Vec<String>, ai_style: String, gearbox: String, race_laps: i64,
    rows: Vec<drive::Row>, chans: Vec<drive::DriveChannel>, last_v: f64, last_t: f64,
    rbuf: Vec<f32>, tbuf: Vec<f32>, t_rep: f64, refline: Vec<(f64, f64)>, laplen: f64, line_total: f64,
    setup: Option<racer_data::setup_text::Params>, tyres: String, note: String,
    pl: PlayerLap,
    pub written: Vec<PathBuf>,
    net: Option<NetRec>,
    pub colour: String,
}

#[derive(Clone, Debug, Default)]
struct NetRec { ids: Option<Vec<u8>>, names: Vec<String>, cars: Vec<String>, field: Vec<String>, me: String, colours: Vec<String>, me_colour: String,
    my_id: u8, humans: usize, set: usize }

pub(crate) fn set_car(set55: bool, v: u8) -> String { if set55 { format!("55s{v}") } else { racer_build::field::ALL67.get(v as usize).map_or("Lotus".to_string(), |e| e.0.to_string()) } }

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PlayerLap { pub s: f64, pub laps: i64, pub lapdist: f64, pub lateral: f64 }
impl Default for PlayerLap { fn default() -> Self { PlayerLap { s: f64::NAN, laps: 0, lapdist: 0.0, lateral: 0.0 } } }
impl PlayerLap {
    pub fn step(&mut self, ps: f64, lat: f64, total: f64, laplen: f64, jump: bool) {
        if !jump && self.s.is_finite() {
            let d = ps - self.s;
            if d < -0.5 * total { self.laps += 1; } else if d > 0.5 * total { self.laps -= 1; }
        }
        self.s = ps; self.lateral = lat;
        self.lapdist = if laplen > 0.0 && total > 0.0 { ps * laplen / total } else { ps };
    }
}

impl Recorder {
    pub fn new(dir: PathBuf, track_folder: &str, car: &str, sw: FileSwitches, s: &Session, gearbox: &str) -> Recorder {
        let mut names: Vec<String> = vec![if car.eq_ignore_ascii_case("lotus") { "You".into() } else { format!("You ({})", if racer_build::field::car55_key(car).is_some() && car.to_ascii_lowercase().starts_with("55") { racer_build::field::player_chassis55(car) } else { racer_build::field::player_chassis(car) }) }];
        names.extend(s.names());
        let pad = s.pad.is_some();
        let refline: Vec<(f64, f64)> = if pad { Vec::new() } else { let l = &s.cline; let step = (l.x.len() / 1500).max(1); (0..l.x.len()).step_by(step).map(|i| (r1(l.x[i]), r1(l.z[i]))).collect() };
        Recorder { dir, track: track_folder.to_string(), car: car.to_string(), sw, nai: s.ai.len(), names, ai_style: if s.opts.simple_ai { "Simple" } else { "Full" }.into(), gearbox: gearbox.into(),
            race_laps: if s.race.cfg.is_race { s.race.cfg.laps_r } else { 0 }, rows: Vec::new(), chans: drive::julia_channels(), last_v: 0.0, last_t: 0.0,
            rbuf: Vec::new(), tbuf: Vec::new(), t_rep: -1.0, refline, laplen: if pad { 0.0 } else { s.lap_length() }, line_total: if pad { 0.0 } else { s.cline.total },
            setup: s.build_report().setup.clone(), tyres: tyre_label(car, s.opts.radial55).into(), note: String::new(), pl: PlayerLap::default(), written: Vec::new(),
            net: s.net.as_ref().map(|_| { let set55 = Self::set55(car); NetRec { field: s.field_types().iter().map(|t| set_car(set55, t.unwrap_or(0))).collect(),
                me: if set55 { racer_build::field::player_chassis55(car).to_string() } else { racer_build::field::player_chassis(car).to_string() }, ..Default::default() } }), colour: String::new() }
    }

    pub(crate) fn set55(car: &str) -> bool { car.to_ascii_lowercase().starts_with("55") && racer_build::field::car55_key(car).is_some() }

    fn sample_net(&mut self, s: &Session) {
        let (Some(nr), Some(n)) = (self.net.as_mut(), s.net.as_ref()) else { return };
        let ids = nr.ids.get_or_insert_with(|| (1..=n.humans() as u8).filter(|id| *id != n.my_id()).collect()).clone();
        (nr.my_id, nr.humans, nr.set) = (n.my_id(), n.humans(), n.opts.set_size as usize);
        if nr.names.len() != ids.len() { nr.names = ids.iter().map(|id| n.name_of(*id)).collect(); nr.cars = vec![String::new(); ids.len()]; }
        nr.colours = ids.iter().map(|id| n.colour_of(*id).unwrap_or_default()).collect();
        nr.me_colour = n.colour_of(n.my_id()).unwrap_or_default();
        let set55 = Self::set55(&self.car);
        let nai = self.nai;
        let aids = n.link.aid_table();
        let auto_of = |id: u8| -> f32 { match aids.get(&id).cloned().flatten() { Some(a) => if iq_common::aids::decode(&a).contains(crate::aids::AUTO_GEARS) { 1.0 } else { 0.0 }, None => -1.0 } };
        for (k, id) in ids.iter().enumerate() {
            let d = n.drawn.iter().find(|d| d.id == *id);
            if let Some(d) = d { nr.cars[k] = set_car(set55, d.car); }
            let p = s.world.poses.get(nai + *id as usize - 1).map_or([0.0, -5000.0, 0.0, 0.0], |p| [p.x, p.y, p.z, p.yaw]);
            self.rbuf.extend(p.map(|x| x as f32));
            let laps = n.tracks.get(id).map_or(0, |t| t.laps);
            self.tbuf.extend([0.0, d.map_or(0.0, |d| d.v) as f32, laps as f32, 0.0, 0.0, 0.0, 0.0, auto_of(*id)]);
        }
    }

    fn track_player(&mut self, s: &Session, rst: bool) {
        let l = &s.cline;
        if s.pad.is_some() || l.x.len() < 3 || !(l.total > 0.0) { return; }
        let c = &s.world.you;
        let (ps, lat) = racer_session::proj::project(l, c.x, c.z, self.pl.s.is_finite().then_some(self.pl.s));
        if ps.is_finite() { self.pl.step(ps, lat, l.total, self.laplen, rst); }
    }
    pub fn player_lap(&self) -> PlayerLap { self.pl }

    pub fn active(&self) -> bool { self.sw.drive_log || self.sw.replay }

    pub fn sample(&mut self, s: &Session, inp: &Input, rst: bool) {
        self.track_player(s, rst);
        let w = &s.world; let c = &w.you;
        if self.sw.drive_log && !rst { let r = self.row(s, inp); self.rows.push(r); }
        if self.sw.replay && s.race.go && !rst && c.t - self.t_rep >= 1.0 / REPLAY_FPS - 1e-9 {
            self.t_rep = c.t;
            self.rbuf.extend([c.t, c.x, c.y, c.z, c.theta].map(|x| x as f32));
            for p in w.poses.iter().take(self.nai) { self.rbuf.extend([p.x, p.y, p.z, p.yaw].map(|x| x as f32)); }
            let f = |x: f64| x as f32;
            let pl = self.pl;
            self.tbuf.extend([f(pl.laps as f64), f(pl.lapdist), f(c.v), f(inp.throttle), f(inp.brake), f(inp.steer), f(inp.clutch), f(c.gear as f64), f(c.rpm), f(pl.lateral),
                f(if c.ontrack { 1.0 } else { 0.0 }), f(if s.race.phase == "race" { 1.0 } else { 0.0 })]);
            self.tbuf.extend(std::iter::repeat(0.0f32).take(20));
            self.tbuf.extend([f(c.pitch), f(c.roll), f(if s.wreck.active { 1.0 } else { 0.0 }), f(s.race.prog / s.race.cfg.cl_total)]);
            for a in 0..2 { for z in 0..3 { for wh in 0..4 { let t = if a == 0 { s.tt.surf[wh][z] } else { s.tt.carc[wh][z] }; self.tbuf.push(f(t)); } } }
            self.tbuf.push(skid_code(w.view.slide.first()));
            self.tbuf.push(if inp.autoshift { 1.0 } else { 0.0 });
            self.tbuf.extend((0..4).map(|i| w.view.tyre.map_or(9.0, |t| t[i] as f32)));
            let (wc, oc) = w.view.engine_c.unwrap_or((-1.0, -1.0));
            self.tbuf.extend([f(wc), f(oc)]);
            self.tbuf.extend((0..4).map(|i| w.view.patch_k.map_or(-1.0, |k| k[i] as f32)));
            for (k, a) in w.ai.iter().enumerate() { let p = &w.poses[k]; self.tbuf.extend([f(a.s), f(a.v), f(a.lap as f64), f(a.lane), f(p.pitch), f(p.roll), skid_code(w.view.slide.get(k + 1)), 1.0]); }
            self.sample_net(s);
        }
    }

    fn row(&mut self, s: &Session, inp: &Input) -> drive::Row {
        let w = &s.world; let c = &w.you;
        let dt = (c.t - self.last_t).max(1e-6);
        let ax = if self.rows.is_empty() { 0.0 } else { (c.v - self.last_v) / dt };
        self.last_v = c.v; self.last_t = c.t;
        let (tu, tv, r, wf, wrl, wrr) = s.player.telemetry();
        let dw = inp.steer * MAXSTEER;
        let mut v: drive::Row = Vec::with_capacity(72);
        let mut p = |k: &str, x: f64| v.push((k.to_string(), x));
        for (k, x) in [
            ("session_time", c.t), ("session_tick", (self.rows.len() + 1) as f64), ("is_on_track", if c.ontrack { 1.0 } else { 0.0 }),
            ("player_track_surface", if c.ontrack { 3.0 } else { 0.0 }), ("speed", c.v), ("engine_rpm", c.rpm), ("gear", c.gear as f64),
            ("throttle", inp.throttle), ("brake", inp.brake), ("clutch_engaged", 1.0 - inp.clutch),
            ("steering_wheel_angle", dw * STEER_RATIO), ("steering_wheel_angle_max", WHEEL_LOCK_DEG.to_radians()),
            ("lap", (self.pl.laps + 1) as f64), ("lap_completed", self.pl.laps as f64), ("lap_dist", self.pl.lapdist),
            ("lap_dist_pct", if self.laplen > 0.0 { self.pl.lapdist / self.laplen } else { 0.0 }),
            ("lap_best_lap_time", s.race.best_lap), ("lap_last_lap_time", s.race.last_lap), ("lap_current_lap_time", c.t - s.race.lap_t0),
            ("yaw", c.theta), ("yaw_rate", r), ("velocity_x", tu), ("velocity_y", tv), ("velocity_z", 0.0),
            ("long_accel", ax), ("lat_accel", c.v * r), ("vert_accel", c.vacc),
            ("wheel_speed_LF", wf * 0.30), ("wheel_speed_RF", wf * 0.30), ("wheel_speed_LR", wrl), ("wheel_speed_RR", wrr),
            ("altitude", c.y), ("pitch", -c.pitch), ("roll", c.roll),
            ("ride_height_LF", c.rh[0]), ("ride_height_RF", c.rh[1]), ("ride_height_LR", c.rh[2]), ("ride_height_RR", c.rh[3]),
            ("track_wetness", 1.0),
        ] { p(k, x); }
        for (i, wn) in ["LF", "RF", "LR", "RR"].iter().enumerate() {
            for (z, zn) in ["left", "middle", "right"].iter().enumerate() {
                p(&format!("tread_temp_{zn}_{wn}"), s.tt.surf[i][z]); p(&format!("carcass_temp_{zn}_{wn}"), s.tt.carc[i][z]);
            }
        }
        v
    }

    pub fn flush(&mut self, final_: bool) {
        if self.sw.drive_log && !self.rows.is_empty() { self.write_ld(); }
        if self.sw.replay && !self.rbuf.is_empty() { self.write_jrt(final_); }
        self.rows.clear(); self.rbuf.clear(); self.tbuf.clear(); self.t_rep = -1.0; self.last_v = 0.0; self.last_t = 0.0; self.pl = PlayerLap::default();
    }

    fn write_ld(&mut self) {
        let (ts, d, t) = stamp();
        let rc = rec_car(&self.car); let venue = venue(&self.track);
        if let Err(e) = std::fs::create_dir_all(&self.dir) { eprintln!("racer: telemetry: {}: {e}", self.dir.display()); return; }
        let base = unused_base(&self.dir, &format!("{rc}_{venue} {ts}"), ".ld"); let base = base.with_extension("");
        let sess: racer_telem::session::Sections = vec![("session".into(), vec![
            ("car".into(), rc.clone()), ("car_name".into(), self.car.clone()), ("track".into(), venue.clone()), ("tyres".into(), self.tyres.clone()),
            ("track_wetness".into(), "1".into()), ("setup_source".into(), "default".into()), ("garage".into(), self.note.clone()), ("date".into(), ts.clone())])];
        let meta = LdMeta { vehicle: rc, venue, date: d, time: t, event: "Sim Racing".into(), session: base.file_name().map(|s| s.to_string_lossy().into_owned()).unwrap_or_default(),
            short_comment: self.car.clone(), ..Default::default() };
        match drive::write_drive_log(&base, &self.rows, 60, &meta, self.setup.as_ref(), Some(&sess), &self.chans) {
            Ok(r) => { eprintln!("racer: wrote telemetry: {}.ld ({} ticks){}", base.display(), self.rows.len(), if r.dropped.is_empty() { String::new() } else { format!(" -- channels not in the table: {}", r.dropped.join(", ")) });
                       self.written.push(PathBuf::from(format!("{}.ld", base.display()))); }
            Err(e) => eprintln!("racer: telemetry export failed: {e}"),
        }
    }

    pub fn jrt_bytes(&self, final_: bool) -> Option<(Vec<u8>, usize)> {
        let others = self.net.as_ref().and_then(|n| n.ids.as_ref()).map_or(0, |i| i.len());
        let ncar = 1 + self.nai + others;
        let (np, tp, ta) = (1 + 4 * ncar, tele_player_names(), tele_ai_names());
        let mut names = self.names.clone();
        let cars = match &self.net {
            Some(n) if others > 0 => {
                names.extend(n.names.iter().cloned());
                let mut c = vec![n.me.clone()]; c.extend(n.field.iter().cloned()); c.extend(n.cars.iter().map(|x| if x.is_empty() { n.me.clone() } else { x.clone() }));
                format!(",\"cars\":{}", jarr(&c))
            }
            Some(n) => { let mut c = vec![n.me.clone()]; c.extend(n.field.iter().cloned()); format!(",\"cars\":{}", jarr(&c)) }
            None => String::new(),
        };
        let mut helmets = vec![self.net.as_ref().map(|n| n.me_colour.clone()).filter(|c| !c.is_empty()).unwrap_or_else(|| self.colour.clone())];
        helmets.extend(std::iter::repeat_n(String::new(), self.nai));
        if let Some(n) = self.net.as_ref().filter(|_| others > 0) { helmets.extend((0..others).map(|k| n.colours.get(k).cloned().unwrap_or_default())); }
        let helmets = format!(",\"helmets\":{}", jarr(&helmets));
        let net = match self.net.as_ref().filter(|_| others > 0) {
            Some(n) => format!(",\"net\":{{\"me\":{},\"ids\":[{}],\"humans\":{},\"set\":{},\"nai\":{}}}", n.my_id, n.ids.as_deref().unwrap_or(&[]).iter().map(|i| i.to_string()).collect::<Vec<_>>().join(","), n.humans, n.set, self.nai),
            None => String::new(),
        };
        let nt = tp.len() + ta.len() * (ncar - 1);
        let nf = (self.rbuf.len() / np).min(self.tbuf.len() / nt);
        if nf == 0 { return None; }
        let gearbox = match tp.iter().position(|n| n == AUTOSHIFT_CH).and_then(|k| self.tbuf.get(k)) { Some(v) => if *v > 0.5 { "auto" } else { "manual" }, None => self.gearbox.as_str() };
        let hdr = format!("{{\"format\":\"jrt\",\"version\":1,\"track\":{},\"laplen\":{:?},\"line_total\":{:?},\"fps\":15,\"ncar\":{ncar},\"nframes\":{nf},\"names\":{},\"names_fictional\":true,\"pose\":[\"t\",\"x\",\"y\",\"z\",\"heading\"],\"tele_player\":{},\"tele_ai\":{},\"final\":{final_},\"sections\":[],\"ai_style\":{},\"carsetup\":\"default\",\"gearbox\":{},\"race_laps\":{},\"classic_ds_step\":25.0,\"classic_ds\":[],\"refline\":[{}]{cars}{helmets}{net}}}",
            jstr(track_key(&self.track)), r1(self.laplen), r1(self.line_total), jarr(&names), jarr(&tp), jarr(&ta), jstr(&self.ai_style), jstr(gearbox), self.race_laps,
            self.refline.iter().map(|p| format!("[{:?},{:?}]", p.0, p.1)).collect::<Vec<_>>().join(","));
        let mut b: Vec<u8> = Vec::with_capacity(hdr.len() + 1 + nf * (np + nt) * 4);
        b.extend(hdr.as_bytes()); b.push(b'\n');
        for f in 0..nf {
            for x in &self.rbuf[f * np..(f + 1) * np] { b.extend(x.to_le_bytes()); }
            for x in &self.tbuf[f * nt..(f + 1) * nt] { b.extend(x.to_le_bytes()); }
        }
        Some((b, nf))
    }

    pub fn replay(&self) -> Option<crate::replay::Jrt> { crate::replay::Jrt::parse(&self.jrt_bytes(false)?.0).ok() }

    fn write_jrt(&mut self, final_: bool) {
        let Some((b, nf)) = self.jrt_bytes(final_) else { return };
        let (ts, _, _) = stamp();
        if let Err(e) = std::fs::create_dir_all(&self.dir) { eprintln!("racer: replay: {}: {e}", self.dir.display()); return; }
        let out = unused_base(&self.dir, &format!("replay_{} {}ai {ts}", track_key(&self.track), self.nai), ".jrt");
        let tmp = out.with_extension("jrt.tmp");
        match std::fs::write(&tmp, &b).and_then(|_| std::fs::rename(&tmp, &out)) {
            Ok(()) => { eprintln!("racer: wrote replay: {} ({nf} frames, {} KB)", out.display(), b.len() / 1024); self.written.push(out); }
            Err(e) => eprintln!("racer: replay export failed: {e}"),
        }
    }
}

pub fn result_path(dir: &Path) -> PathBuf { match std::env::var("JM_RESULT_FILE") { Ok(p) if !p.is_empty() => PathBuf::from(p), _ => dir.join("last_race_result.txt") } }

#[cfg(test)]
mod player_lap_tests {
    use super::PlayerLap;
    #[test]
    fn laps_count_at_the_line_and_a_reset_counts_none() {
        let (total, laplen) = (1000.0, 990.0);
        let mut p = PlayerLap::default();
        for s in [36.0, 400.0, 800.0, 990.0, 5.0, 500.0, 995.0, 10.0] { p.step(s, 1.5, total, laplen, false); }
        assert_eq!(p.laps, 2);
        assert!((p.lapdist - 9.9).abs() < 1e-9 && p.lateral == 1.5);
        p.step(998.0, 0.0, total, laplen, false);
        assert_eq!(p.laps, 1, "backwards over the line");
        p.step(20.0, 0.0, total, laplen, true);
        assert_eq!(p.laps, 1, "a reset to the track is no crossing");
    }
}
