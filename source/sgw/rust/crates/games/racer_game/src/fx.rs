// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use racer_fx::adapter::{LowSpeed, TrailTable};
use racer_fx::ffb::{jolt_decay, Config, FfbExtra, Fx};
use racer_fx::ffbdev::{EvdevSink, FfbDevice, Op, RecordSink};
use racer_fx::ffport::PortSink;
use iq_pad::haptic::FfWheel;
use racer_fx::sound::{load_wav, resample44k, Engine, Sound, SoundCar, SoundOut};
use racer_session::Session;
use racer_sim::world::Input;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Switch { Auto, On, Off, Record }
impl Switch {
    pub fn parse(s: &str) -> Result<Switch, String> {
        match s { "auto" => Ok(Switch::Auto), "on" => Ok(Switch::On), "off" => Ok(Switch::Off), "record" => Ok(Switch::Record), _ => Err(format!("{s}: auto, on, off or record")) }
    }
}

#[derive(Clone, Debug)]
pub struct FxOptions { pub sound: Switch, pub ffb: Switch, pub offscreen: bool, pub data_root: PathBuf, pub car: String,
    pub out_dir: Option<PathBuf> }

enum Dev { Rec(FfbDevice<RecordSink>), Evdev(FfbDevice<EvdevSink>), Port(FfbDevice<PortSink<FfWheel>>) }
impl Dev {
    fn apply(&mut self, e: &racer_fx::ffb::FfbEffect) { match self { Dev::Rec(d) => d.apply(e), Dev::Evdev(d) => d.apply(e), Dev::Port(d) => d.apply(e) } }
    fn shutdown(&mut self) { match self { Dev::Rec(d) => d.shutdown(), Dev::Evdev(d) => d.shutdown(), Dev::Port(d) => d.shutdown() } }
    fn zero(&mut self) { match self { Dev::Rec(d) => d.set_force(0.0), Dev::Evdev(d) => d.set_force(0.0), Dev::Port(d) => d.set_force(0.0) } }
    fn level(&self) -> Option<i16> { match self { Dev::Rec(d) => d.sink.constant_level(), Dev::Evdev(d) => Some(d.level()), Dev::Port(d) => Some(d.level()) } }
}

fn ff_log_path(out_dir: Option<&Path>) -> PathBuf {
    let name = "ff-racer.txt";
    let exe_dir = std::env::current_exe().ok().and_then(|e| e.parent().map(Path::to_path_buf));
    for d in exe_dir.iter().map(PathBuf::as_path).chain(out_dir) {
        let p = d.join(name);
        if std::fs::OpenOptions::new().create(true).append(true).open(&p).is_ok() { return p; }
    }
    std::env::temp_dir().join(name)
}

#[derive(Clone, Debug, Default)]
pub struct FxStats {
    pub ffb_frames: u64, pub ffb_written: u64, pub ffb_nonzero: u64, pub ffb_max: f64, pub ffb_exit: [u64; 4], pub ffb_sum_abs: f64, pub jolts: u64,
    pub ffb_quiet: u64,
    pub snd_frames: u64, pub snd_buffers: u64, pub snd_hashes: std::collections::HashSet<String>, pub snd_first: Option<String>, pub snd_last: Option<String>,
    pub rpm_min: f64, pub rpm_max: f64, pub load_min: f64, pub load_max: f64,
}

pub struct FxRig {
    fx: Fx, dev: Option<Dev>, low: LowSpeed, xffb: bool, c55: bool, trail_warned: bool, have_trail: bool,
    sound: Option<Arc<Mutex<Sound>>>, out: Option<SoundOut>, rec: Option<iq_audio::Stream>,
    pub stats: FxStats, pub notes: Vec<String>,
    log: Option<std::fs::File>,
    quiet: bool,
    ff_log: Option<PathBuf>,
    ff_seen: u64,
}

const CAR_WAV: [(&str, &str); 7] = [("lotus", "66fordV8"), ("eagle", "66wesV12"), ("ferrari", "66ferV12"), ("brabham", "66repV8"), ("cooper", "66masaV12"), ("honda", "66honV12"), ("brm", "66brmH16")];
pub fn wav55(data: &Path, key: &str) -> Option<String> {
    let slot = key.trim().to_ascii_lowercase().strip_prefix("55s")?.to_string();
    let cst = racer_data::carset::ci_find(&data.join("Mods").join("GEM+"), "classic55.cst")?;
    let txt = String::from_utf8_lossy(&std::fs::read(cst).ok()?).into_owned();
    let mut in_car = false;
    for l in txt.lines() {
        let t = l.trim();
        if t.starts_with('[') { in_car = t.eq_ignore_ascii_case(&format!("[Car{slot}]")); continue; }
        if in_car { if let Some((k, v)) = t.split_once('=') { if k.trim().eq_ignore_ascii_case("sound") { let v = v.trim().to_string(); return data.join("sound").join(format!("{v}.wav")).is_file().then_some(v); } } }
    }
    None
}
pub fn is_key55(car: &str) -> bool { let l = car.trim().to_ascii_lowercase(); l.len() == 4 && l.starts_with("55s") && l.as_bytes()[3].is_ascii_digit() }

pub fn sound_car55(key: &str) -> Option<SoundCar> {
    let x = racer_build::xply::classic55_fig(key)?;
    let kr = racer_build::xply::kr(x);
    let (gears, fin) = racer_build::build55::box_of(x);
    Some(SoundCar { kr, kp: racer_build::xply::car_kp55(x, kr), gears, final_drive: fin / kr, rw_r: 0.334 })
}

fn wav_stem(car: &str) -> &'static str { let k = car.trim().to_lowercase(); CAR_WAV.iter().find(|(n, _)| *n == k).map(|x| x.1).unwrap_or("66fordV8") }

fn loop_of(dir: &Path, stem: &str) -> Option<Vec<f32>> {
    let b = std::fs::read(dir.join(format!("{stem}.wav"))).ok()?;
    let (d, sr) = load_wav(&b).ok()?;
    Some(resample44k(&d, sr))
}

pub fn trail_path(data: &Path) -> Option<PathBuf> {
    if let Ok(p) = std::env::var("RACER_FFB_TABLE") { let p = PathBuf::from(p); if p.is_file() { return Some(p); } }
    if let Ok(p) = std::env::var("RACER_FFB_TRAIL") { let p = PathBuf::from(p); if p.is_file() { return Some(p); } }
    let p = data.join("crossply_ffb_data.jl"); if p.is_file() { Some(p) } else { None }
}

impl FxRig {
    pub fn build(o: &FxOptions, session: &Session, person: bool) -> Option<FxRig> { FxRig::build_for(o, session, person, "") }

    pub fn build_for(o: &FxOptions, session: &Session, person: bool, steer_with: &str) -> Option<FxRig> {
        let mut notes = Vec::new();
        let mut ff_log = None;
        let want_snd = o.sound != Switch::Off;
        let mut mode = match o.sound { Switch::Record => iq_audio::Mode::Record, Switch::Off => iq_audio::Mode::Off, _ => iq_audio::Audio::from_env().mode() };
        if o.offscreen && mode == iq_audio::Mode::Device { mode = iq_audio::Mode::Record; notes.push("sound: offscreen run, recording only (no sound card is played)".into()); }
        let (mut sound, mut out, mut rec) = (None, None, None);
        if want_snd && mode != iq_audio::Mode::Off {
            let dir = o.data_root.join("sound");
            let live = mode != iq_audio::Mode::Device || iq_audio::Stream::open(iq_audio::Mode::Device, 44100, 2, 300_000).is_live();
            if !live { if o.sound == Switch::On { notes.push("sound: no sound card could be opened".into()); } }
            else if let Some((stem, lp)) = { let own = if is_key55(&o.car) { wav55(&o.data_root, &o.car) } else { None };
                    match own { Some(w) => loop_of(&dir, &w).map(|l| (w, l)), None => loop_of(&dir, wav_stem(&o.car)).map(|l| (wav_stem(&o.car).to_string(), l)) } } {
                let mut e = Engine::new(lp);
                let names = session.names();
                let ai: Vec<Vec<f32>> = (0..session.ai.len()).map(|k| {
                    let chassis = names.get(k).and_then(|n| n.rsplit_once('(')).map(|(_, c)| c.trim_end_matches(')').to_string()).unwrap_or_default();
                    (if is_key55(&o.car) { racer_build::field::car55_key(&chassis).and_then(|k| wav55(&o.data_root, k)).and_then(|w| loop_of(&dir, &w)) } else { None }).or_else(|| loop_of(&dir, wav_stem(&chassis))).unwrap_or_default() }).collect();
                e.set_ai(ai);
                let set = &session.player.car.set;
                let car = if is_key55(&o.car) { sound_car55(&o.car).unwrap_or_else(|| SoundCar { kr: set.car_kr, kp: 1.0, gears: set.gears.clone(), final_drive: set.final_, rw_r: set.rw_r }) }
                          else { SoundCar { kr: set.car_kr, kp: racer_build::carphys::car_phys(&o.car).kp, gears: set.gears.clone(), final_drive: set.final_, rw_r: set.rw_r } };
                notes.push(format!("sound: engine figures kR {:.4} kP {:.4}, {} gears, final {:.3}", car.kr, car.kp, car.gears.len(), car.final_drive));
                let s = Arc::new(Mutex::new(Sound::new(e, car)));
                if mode == iq_audio::Mode::Device { out = Some(SoundOut::spawn(s.clone(), mode, None)); }
                else { rec = Some(iq_audio::Stream::open(iq_audio::Mode::Record, 44100, 2, 0)); }
                notes.push(format!("sound: engine loop {} and {} AI voices, {}", stem, session.ai.len(), if mode == iq_audio::Mode::Device { "to the sound card" } else { "recording (no device)" }));
                sound = Some(s);
            } else { notes.push(format!("sound: no engine loop {}.wav under {} (data root without the sound folder): silent", wav_stem(&o.car), dir.display())); }
        }
        let mut dev = None;
        if o.ffb != Switch::Off {
            let autocenter_off = std::env::var("JM_FFB_AUTOCENTER_OFF").map(|v| v != "0").unwrap_or(true);
            if o.ffb == Switch::Record || (o.offscreen && o.ffb != Switch::Off) {
                dev = FfbDevice::open(RecordSink::default(), autocenter_off).map(Dev::Rec);
                notes.push("ffb: recording the effect stream (no device is driven)".into());
            } else if (person || o.ffb == Switch::On) && iq_pad::sdl::wanted() {
                let p = ff_log_path(o.out_dir.as_deref());
                let _ = std::fs::write(&p, format!("Sim Racing force feedback (Windows, SDL haptic), release {}\nsteering controller: {}\n", iq_common::release::built(), if steer_with.is_empty() { "-" } else { steer_with }));
                ff_log = Some(p);
                match iq_pad::sdl::hub() {
                    None => notes.push(format!("ffb: no force feedback: SDL is not available ({})", iq_pad::sdl::failure().map(|f| f.backend).unwrap_or_default())),
                    Some(hub) => match iq_pad::sdl_win::ff_open(&hub, steer_with) {
                        Ok(w) => match FfbDevice::open(PortSink::new(w), autocenter_off) {
                            Some(d) => { dev = Some(Dev::Port(d)); notes.push(format!("ffb: force feedback through SDL haptic ({}), the wheel's own centring {}", hub.status().backend, if autocenter_off { "off" } else { "kept" })); }
                            None => notes.push("ffb: the force-feedback wheel refused the constant force".into()),
                        },
                        Err(e) => notes.push(format!("ffb: {e}")),
                    },
                }
            } else if person || o.ffb == Switch::On {
                match racer_fx::ffbdev::open_device(autocenter_off) {
                    Some(d) => { dev = Some(Dev::Evdev(d)); notes.push("ffb: force feedback wheel found, driving it".into()); }
                    None => if o.ffb == Switch::On { notes.push("ffb: no force-feedback wheel found".into()); } }
            }
        }
        let mut fx = Fx::new(Config::from_env());
        let cross = session.player.case.obs.FL_s.is_some();
        let (mut xffb, mut have_trail) = (false, false);
        if cross {
            match trail_path(&o.data_root).and_then(|p| TrailTable::load(&p).ok()) {
                Some(t) => { fx.set_trail(move |s| t.eval(s)); xffb = true; have_trail = true; notes.push("ffb: period-accurate (cross-ply) tyre law with the classic trail table".into()); }
                None => notes.push("ffb: a car on period-accurate tyres but no trail table (RACER_FFB_TABLE, RACER_FFB_TRAIL or <data>/crossply_ffb_data.jl): the modern tyre law".into()),
            }
        }
        if let Some(p) = &ff_log { append(p, &notes.iter().filter(|n| n.starts_with("ffb")).map(|n| format!("{n}\n")).collect::<String>()); }
        if sound.is_none() && dev.is_none() { for n in &notes { eprintln!("racer: {n}"); } return None; }
        let log = std::env::var("RACER_FX_LOG").ok().and_then(|p| { let p = PathBuf::from(p);
            let p = if p.is_relative() { match &o.out_dir { Some(d) => { let _ = std::fs::create_dir_all(d); d.join(p) } None => p } } else { p };
            std::fs::File::create(p).ok() });
        Some(FxRig { fx, dev, low: LowSpeed::from_env(), xffb, c55: is_key55(&o.car), trail_warned: false, have_trail, sound, out, rec, stats: FxStats { rpm_min: f64::INFINITY, load_min: f64::INFINITY, ..Default::default() }, notes, log, quiet: false, ff_log, ff_seen: 0 })
    }

    pub fn wants_ffb(&self) -> bool { self.dev.is_some() }
    pub fn new_session(&mut self) { self.fx.new_session(); }

    pub fn quiet(&mut self) {
        if self.quiet { return; }
        self.quiet = true;
        if let Some(d) = self.dev.as_mut() { d.zero(); self.stats.ffb_quiet += 1; }
    }
    pub fn device_level(&self) -> Option<i16> { self.dev.as_ref().and_then(|d| d.level()) }

    pub fn tick(&mut self, session: &mut Session, sim: &Input) {
        let dt = 1.0 / 60.0;
        self.quiet = false;
        let w = &session.world;
        let frames0 = self.stats.ffb_frames;
        if let Some(dev) = self.dev.as_mut() {
            if let Some(snap) = session.ffb_snap.take() {
                let x = FfbExtra::from_obs(&snap.obs, w.you.v, self.xffb, self.c55, self.low,
                                           FfbExtra { dt, jolt: snap.jolt, pedals: (sim.throttle, sim.brake), adrive: false, steer_gain: 0.0, ..Default::default() });
                let e = self.fx.step(w, &x);
                dev.apply(&e);
                let s = &mut self.stats;
                s.ffb_frames += 1; s.ffb_written += e.write as u64; s.ffb_nonzero += (e.level != 0) as u64; s.ffb_max = s.ffb_max.max(e.force.abs());
                s.ffb_exit[(e.exit as usize).min(3)] += 1; s.ffb_sum_abs += e.force.abs(); s.jolts += (snap.jolt.abs() > 0.05) as u64;
                if let Some(f) = self.log.as_mut() { use std::io::Write; if s.ffb_frames % 30 == 0 { let _ = writeln!(f, "ffb t {:.2} v {:.1} exit {} force {:.4} level {} jolt {:.3} tau {:.3}", w.session.t, w.you.v, e.exit, e.force, e.level, snap.jolt, x.tau); } }
                session.ffb_jolt = jolt_decay(session.ffb_jolt, dt);
            }
        }
        if self.stats.ffb_frames != frames0 && self.stats.ffb_frames % 30 == 0 { let summary = self.stats.ffb_frames % 600 == 0; self.ff_diag(summary); }
        if let Some(sound) = &self.sound {
            let thr = sim.throttle * session.engine_power();
            let mut s = sound.lock().unwrap_or_else(|e| e.into_inner());
            s.step(w, dt, thr);
            let st = &mut self.stats;
            st.snd_frames += 1; st.rpm_min = st.rpm_min.min(s.eng.rpm); st.rpm_max = st.rpm_max.max(s.eng.rpm); st.load_min = st.load_min.min(s.eng.load); st.load_max = st.load_max.max(s.eng.load);
            if let Some(r) = self.rec.as_mut() {
                let buf = s.mix(735);
                drop(s);
                r.write(&buf);
                if let Some(l) = r.log().last() { st.snd_buffers += 1; st.snd_hashes.insert(l.clone()); if st.snd_first.is_none() { st.snd_first = Some(l.clone()); } st.snd_last = Some(l.clone()); }
                if let Some(f) = self.log.as_mut() { use std::io::Write; if st.snd_frames % 30 == 0 { let _ = writeln!(f, "snd t {:.2} rpm {:.0} load {:.3} peak {:.3} {}", w.session.t, w.you.rpm, thr, buf.iter().fold(0.0f32, |a, b| a.max(b.abs())), r.log().last().map(|x| x.as_str()).unwrap_or("")); } }
            }
        }
    }

    fn ff_diag(&mut self, summary: bool) {
        let (Some(p), Some(Dev::Port(d))) = (&self.ff_log, &self.dev) else { return };
        let Ok(st) = d.sink.port.shared.status.lock() else { return };
        let mut text: String = st.events_since(self.ff_seen).iter().map(|e| format!("event {e}\n")).collect();
        if st.event_count > self.ff_seen + st.events.len() as u64 { text = format!("({} events not kept)\n{text}", st.event_count - self.ff_seen - st.events.len() as u64); }
        self.ff_seen = st.event_count;
        if summary { text += &format!("every 10 s: {}\n", st.diag(iq_pad::haptic::now_ms())); }
        drop(st);
        if !text.is_empty() { append(p, &text); }
    }

    pub fn finish(&mut self) {
        for n in &self.notes { eprintln!("racer: {n}"); }
        let s = &self.stats;
        if s.ffb_frames > 0 {
            let ops = match &self.dev { Some(Dev::Rec(d)) => Some((d.sink.ops.iter().filter(|o| matches!(o, Op::Upload(_))).count(), d.sink.ops.iter().filter(|o| matches!(o, Op::Event(_))).count())), _ => None };
            eprintln!("racer: ffb: {} frames, {} written, {} with a non-zero level, max |force| {:.3}, mean |force| {:.4}, exits held-AI/held-arm/force {}/{}/{}, {} frames with a jolt above 0.05{}",
                      s.ffb_frames, s.ffb_written, s.ffb_nonzero, s.ffb_max, s.ffb_sum_abs / s.ffb_frames as f64, s.ffb_exit[1], s.ffb_exit[2], s.ffb_exit[3], s.jolts,
                      ops.map(|(u, e)| format!("; record sink: {u} uploads, {e} events")).unwrap_or_default());
        }
        if s.snd_frames > 0 {
            eprintln!("racer: sound: {} ticks, engine rpm {:.0}..{:.0}, loudness {:.3}..{:.3}; {} recorded buffers of 735 frames, {} distinct, first {} last {}",
                      s.snd_frames, s.rpm_min, s.rpm_max, s.load_min, s.load_max, s.snd_buffers, s.snd_hashes.len(), s.snd_first.clone().unwrap_or_default(), s.snd_last.clone().unwrap_or_default());
        }
        self.ff_diag(true);
        if let Some(mut d) = self.dev.take() {
            let wheel = if let Dev::Port(p) = &d { Some(p.sink.port.shared.clone()) } else { None };
            d.shutdown();
            if let (Some(p), Some(sh)) = (&self.ff_log, wheel) {
                let st = sh.status.lock().map(|s| s.clone()).unwrap_or_default();
                let s = &self.stats;
                let text = format!("race: {} frames, {} with a force, largest force asked {:.3} (1 = full scale)\nwheel: taken {} time{}, {} level updates sent, largest level sent {} of 32767 ({:.0} %)\neffects the wheel has: {}\nerrors: {}{}\nrecovered after an error {} time{}; started again by the watchdog {} time{}; force wanted but off {}\nlast: {}\nall effects stopped, the wheel's centring given back\n",
                    s.ffb_frames, s.ffb_nonzero, s.ffb_max, st.binds, if st.binds == 1 { "" } else { "s" }, st.updates, st.max_sent, st.max_sent as f64 / 327.67,
                    iq_pad::haptic::FfInfo { opened: true, supported: st.supported, ..Default::default() }.effects().join(", "),
                    st.error_count, if st.errors.is_empty() { String::new() } else { format!(" (the last: {})", st.errors.join("; ")) },
                    st.recoveries, if st.recoveries == 1 { "" } else { "s" }, st.restarts, if st.restarts == 1 { "" } else { "s" }, iq_pad::haptic::secs(st.off_ms), st.note);
                append(p, &text);
            }
        }
        if let Some(o) = self.out.take() { let _ = o.stop(); }
        let _ = (self.trail_warned, self.have_trail);
    }
}

fn append(p: &Path, text: &str) {
    use std::io::Write;
    if let Ok(mut f) = std::fs::OpenOptions::new().create(true).append(true).open(p) { let _ = f.write_all(text.as_bytes()); }
}
