// SPDX-License-Identifier: MPL-2.0

use crate::camera::{CameraRig, CAMERAS};
use crate::input::Human;
use crate::sim::Sim;
use bevy::input::mouse::AccumulatedMouseMotion;
use bevy::prelude::*;
use std::net::{SocketAddr, UdpSocket};
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};

pub const TRACK_PORT: u16 = 4242;
pub const TRACK_FRESH: f32 = 0.5;
pub const MOUSE_YAW: f32 = 0.004;
pub const HEAD_RATE: f32 = 2.6;

#[derive(Clone, Copy, Debug, PartialEq, Default)]
pub struct Pose6 {
    pub x: f64,
    pub y: f64,
    pub z: f64,
    pub yaw: f64,
    pub pitch: f64,
    pub roll: f64,
}

pub fn parse_packet(pk: &[u8]) -> Option<Pose6> {
    if pk.len() < 48 {
        return None;
    }
    let f = |i: usize| f64::from_le_bytes(pk[i * 8..i * 8 + 8].try_into().unwrap());
    Some(Pose6 { x: f(0), y: f(1), z: f(2), yaw: f(3), pitch: f(4), roll: f(5) })
}

pub fn turn_view(body_yaw: f32, track_yaw: f32, track_pitch: f32) -> (f32, f32) {
    let (bx, bz) = (body_yaw.sin(), body_yaw.cos());
    let yaw = bz.atan2(bx) + track_yaw.to_radians();
    let pitch = (track_pitch.clamp(-60.0, 60.0) - 8.0).to_radians();
    (yaw, pitch)
}

pub fn status_text(on: bool, busy: bool, port: u16) -> String {
    if !on {
        "OFF (no network port opened)".into()
    } else if busy {
        format!("ON, but port {port} is in use by another program")
    } else {
        format!("ON: head poses read on this computer's port {port}")
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Source {
    Off,
    Webcam,
    IrTracker,
    IrClip,
    Program,
}

pub const SOURCE_KEYS: [&str; 6] = ["auto", "off", "webcam", "ir-tracker", "ir-clip", "program"];

impl Source {
    pub fn key(self) -> &'static str {
        match self {
            Source::Off => "off",
            Source::Webcam => "webcam",
            Source::IrTracker => "ir-tracker",
            Source::IrClip => "ir-clip",
            Source::Program => "program",
        }
    }
    pub fn from_key(k: &str) -> Option<Source> {
        [Source::Off, Source::Webcam, Source::IrTracker, Source::IrClip, Source::Program].into_iter().find(|s| s.key() == k)
    }
    pub fn label(self) -> &'static str {
        match self {
            Source::Off => "off",
            Source::Webcam => "webcam (reads where your face is)",
            Source::IrTracker => "head tracker (infrared)",
            Source::IrClip => "infrared clip and camera",
            Source::Program => "a head-tracking program of your own (port 4242)",
        }
    }
    pub fn kind(self) -> Option<iq_sgwplay::headtracker::Kind> {
        use iq_sgwplay::headtracker::Kind;
        match self {
            Source::Webcam => Some(Kind::Webcam),
            Source::IrTracker => Some(Kind::IrTracker),
            Source::IrClip => Some(Kind::IrClip),
            _ => None,
        }
    }
}

pub fn source_of(key: &str, old_on: bool, global: Option<iq_sgwplay::headtracker::Kind>) -> Source {
    use iq_sgwplay::headtracker::Kind;
    match Source::from_key(key) {
        Some(s) => s,
        None if old_on => Source::Program,
        None => match global {
            Some(Kind::Webcam) => Source::Webcam,
            Some(Kind::IrTracker) => Source::IrTracker,
            Some(Kind::IrClip) => Source::IrClip,
            None => Source::Off,
        },
    }
}

pub fn global() -> Option<iq_sgwplay::headtracker::Kind> {
    if cfg!(test) {
        return None;
    }
    let mut g = GLOBAL.lock().unwrap_or_else(|e| e.into_inner());
    *g.get_or_insert_with(read_global)
}

fn read_global() -> Option<iq_sgwplay::headtracker::Kind> {
    let env = iq_sgwplay::headtracker::Env::from_env();
    let set = iq_sgwplay::headtracker::Setting::load(&env);
    set.on.then_some(set.kind)
}

pub fn refresh_global() {
    *GLOBAL.lock().unwrap_or_else(|e| e.into_inner()) = None;
}

static GLOBAL: std::sync::Mutex<Option<Option<iq_sgwplay::headtracker::Kind>>> = std::sync::Mutex::new(None);

pub fn source(s: &crate::settings::Settings) -> Source {
    source_of(&s.head_source, s.head_tracker || s.headset_look == "tracker", global())
}

pub const SMOOTH: [f32; 4] = [0.0, 0.04, 0.08, 0.16];
pub const SMOOTH_NAMES: [&str; 4] = ["off", "light", "medium", "strong"];
pub const DEADS: [f64; 5] = [0.0, 0.5, 1.0, 2.0, 4.0];
pub const DEAD: f64 = 0.5;
pub const INVERTS: [&str; 4] = ["none", "yaw", "pitch", "both"];
pub const LEAN_MAX: [f64; 3] = [8.0, 5.0, 8.0];
pub const ROLL_MAX: f64 = 30.0;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FilterCfg {
    pub smooth: f32,
    pub dead: f64,
    pub invert_yaw: bool,
    pub invert_pitch: bool,
    pub lean: bool,
}

impl Default for FilterCfg {
    fn default() -> Self {
        FilterCfg { smooth: SMOOTH[1], dead: DEAD, invert_yaw: false, invert_pitch: false, lean: true }
    }
}

impl FilterCfg {
    pub fn of(s: &crate::settings::Settings) -> FilterCfg {
        FilterCfg {
            smooth: SMOOTH[(s.head_smooth.clamp(0, 3)) as usize],
            dead: s.head_dead,
            invert_yaw: s.head_invert == "yaw" || s.head_invert == "both",
            invert_pitch: s.head_invert == "pitch" || s.head_invert == "both",
            lean: s.head_lean,
        }
    }
}

fn wrap_deg(d: f64) -> f64 {
    (d + 180.0).rem_euclid(360.0) - 180.0
}

pub fn dead_zone(v: f64, d: f64) -> f64 {
    v.signum() * (v.abs() - d).max(0.0)
}

pub fn shape(raw: &Pose6, zero: &Pose6, cfg: &FilterCfg) -> Pose6 {
    let mut yaw = dead_zone(wrap_deg(raw.yaw - zero.yaw), cfg.dead);
    let mut pitch = dead_zone(raw.pitch - zero.pitch, cfg.dead);
    let roll = dead_zone(wrap_deg(raw.roll - zero.roll), cfg.dead);
    if cfg.invert_yaw {
        yaw = -yaw;
    }
    if cfg.invert_pitch {
        pitch = -pitch;
    }
    if !cfg.lean {
        return Pose6 { yaw, pitch, ..Default::default() };
    }
    let l = |v: f64, i: usize| v.clamp(-LEAN_MAX[i], LEAN_MAX[i]);
    Pose6 { x: l(raw.x - zero.x, 0), y: l(raw.y - zero.y, 1), z: l(raw.z - zero.z, 2), yaw, pitch, roll: roll.clamp(-ROLL_MAX, ROLL_MAX) }
}

#[derive(Clone, Copy, Debug, Default)]
pub struct HeadFilter {
    pub zero: Pose6,
    out: Option<Pose6>,
}

impl HeadFilter {
    pub fn step(&mut self, raw: &Pose6, cfg: &FilterCfg, dt: f32) -> Pose6 {
        let want = shape(raw, &self.zero, cfg);
        let k = if cfg.smooth <= 0.0 { 1.0 } else { 1.0 - (-(dt.max(0.0) / cfg.smooth) as f64).exp() };
        let out = match self.out {
            None => want,
            Some(o) => {
                let e = |a: f64, b: f64| a + (b - a) * k;
                Pose6 { x: e(o.x, want.x), y: e(o.y, want.y), z: e(o.z, want.z), yaw: o.yaw + wrap_deg(want.yaw - o.yaw) * k, pitch: e(o.pitch, want.pitch), roll: e(o.roll, want.roll) }
            }
        };
        self.out = Some(out);
        out
    }
    pub fn recentre(&mut self, raw: &Pose6) {
        self.zero = *raw;
        self.out = None;
    }
    pub fn reset(&mut self) {
        self.out = None;
    }
}

static RECENTRE: AtomicBool = AtomicBool::new(false);

pub fn request_recentre() {
    RECENTRE.store(true, Ordering::Relaxed);
}

static RECEIVING: AtomicBool = AtomicBool::new(false);

pub fn receiving() -> bool {
    RECEIVING.load(Ordering::Relaxed)
}

#[derive(Resource)]
pub struct TrackerReader {
    sock: Option<UdpSocket>,
    pub on: bool,
    pub busy: bool,
    pub port: u16,
    pub pose: Pose6,
    at: Option<Instant>,
    pub filter: HeadFilter,
    pub head: Option<Pose6>,
}

impl Default for TrackerReader {
    fn default() -> Self {
        let port = std::env::var("VU_TRACK_PORT").ok().and_then(|v| v.parse::<u16>().ok()).unwrap_or(TRACK_PORT);
        TrackerReader { sock: None, on: false, busy: false, port, pose: Pose6::default(), at: None, filter: HeadFilter::default(), head: None }
    }
}

impl TrackerReader {
    pub fn listen(&mut self, on: bool) {
        self.sock = None;
        self.busy = false;
        self.at = None;
        self.on = on;
        if !on {
            return;
        }
        let addr = SocketAddr::from(([127, 0, 0, 1], self.port));
        match UdpSocket::bind(addr).and_then(|s| s.set_nonblocking(true).map(|_| s)) {
            Ok(s) => self.sock = Some(s),
            Err(_) => {
                self.busy = true;
                eprintln!("{}", status_text(true, true, self.port));
            }
        }
    }

    pub fn is_open(&self) -> bool {
        self.sock.is_some()
    }

    pub fn local_port(&self) -> Option<u16> {
        self.sock.as_ref().and_then(|s| s.local_addr().ok()).map(|a| a.port())
    }

    pub fn read(&mut self) {
        let Some(s) = &self.sock else { return };
        let mut buf = [0u8; 128];
        while let Ok(n) = s.recv(&mut buf) {
            if let Some(p) = parse_packet(&buf[..n]) {
                self.pose = p;
                self.at = Some(Instant::now());
            }
        }
    }

    pub fn tracking(&self) -> bool {
        self.at.map(|t| t.elapsed() < Duration::from_secs_f32(TRACK_FRESH)).unwrap_or(false)
    }

    pub fn status(&self) -> String {
        status_text(self.on, self.busy, self.port)
    }

    pub fn update_head(&mut self, cfg: &FilterCfg, dt: f32, recentre: bool) {
        if !self.tracking() {
            self.filter.reset();
            self.head = None;
            return;
        }
        if recentre {
            let p = self.pose;
            self.filter.recentre(&p);
        }
        let p = self.pose;
        self.head = Some(self.filter.step(&p, cfg, dt));
    }
}

#[allow(clippy::too_many_arguments)]
pub fn track_system(
    human: Option<Res<Human>>,
    mut rd: ResMut<TrackerReader>,
    mut rig: ResMut<CameraRig>,
    sim: NonSend<Sim>,
    keys: Option<Res<ButtonInput<KeyCode>>>,
    time: Res<Time<Real>>,
    mut first: Local<bool>,
) {
    let s = human.as_ref().map(|h| &h.s).unwrap_or(&crate::args::config().settings);
    let src = source(s);
    let want = src != Source::Off;
    if !*first || rd.on != want {
        *first = true;
        rd.listen(want);
        crate::headsrc::want(src);
    }
    rd.read();
    let typed = keys.as_ref().is_some_and(|k| k.just_pressed(KeyCode::Home)) && !human.as_ref().is_some_and(|h| h.menu_up);
    let recentre = RECENTRE.swap(false, Ordering::Relaxed) || typed;
    let cfg = FilterCfg::of(s);
    rd.update_head(&cfg, time.delta_secs().min(0.1), recentre);
    RECEIVING.store(rd.head.is_some(), Ordering::Relaxed);
    rig.track = rd.head.map(|p| (p.yaw as f32, p.pitch as f32));
    if rig.track.is_some() || CAMERAS[rig.mode] == "turn" {
        rig.body_yaws.clear();
        rig.body_yaws.extend(sim.bodies.iter().map(|b| b.yaw));
    }
}

pub fn mouse_turn_system(motion: Res<AccumulatedMouseMotion>, human: Option<Res<Human>>, rd: Res<TrackerReader>, mut rig: ResMut<CameraRig>, mut sim: NonSendMut<Sim>) {
    let Some(h) = human else { return };
    if motion.delta.x == 0.0 || !h.keyboard || h.menu_up || rd.tracking() {
        return;
    }
    let m = &mut sim.m;
    if CAMERAS[rig.mode] != "turn" || m.human_team < 0 {
        return;
    }
    let ht = m.human_team;
    let hp = CameraRig::head_player(m, ht.max(0));
    if m.offence != ht || rig.head_stick || hp != m.holder {
        rig.mouse_turn(motion.delta.x);
    }
}

fn stop_on_exit(mut exiting: MessageReader<AppExit>) {
    if exiting.read().count() > 0 {
        crate::headsrc::stop_ours();
    }
}

pub struct TrackerPlugin;

impl Plugin for TrackerPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<TrackerReader>()
            .add_systems(Update, (track_system, mouse_turn_system).chain().before(crate::camera::drive_camera))
            .add_systems(Last, stop_on_exit);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::settings::Settings;

    fn packet(v: [f64; 6]) -> Vec<u8> {
        v.iter().flat_map(|x| x.to_le_bytes()).collect()
    }

    fn held_port() -> (UdpSocket, u16) {
        let s = UdpSocket::bind("127.0.0.1:0").unwrap();
        let p = s.local_addr().unwrap().port();
        (s, p)
    }

    #[test]
    fn parses_six_doubles_and_ignores_short_packets() {
        let p = parse_packet(&packet([1.0, 2.0, 3.0, 30.0, 20.0, -5.0])).unwrap();
        assert_eq!(p, Pose6 { x: 1.0, y: 2.0, z: 3.0, yaw: 30.0, pitch: 20.0, roll: -5.0 });
        assert!(parse_packet(&[0u8; 47]).is_none());
    }

    #[test]
    fn view_matches_main_gd_by_hand() {
        let (yaw, pitch) = turn_view(0.5, 30.0, 20.0);
        assert!((yaw - 1.594395).abs() < 1e-5, "{yaw}");
        assert!((pitch - 0.209440).abs() < 1e-5, "{pitch}");
        assert!((turn_view(0.5, 0.0, 90.0).1 - 52f32.to_radians()).abs() < 1e-6);
        let pose = crate::camera::turn_pose(Vec3::new(10.0, 1.6, 5.0), yaw, pitch, false);
        assert!((pose.pos - Vec3::new(10.008259, 1.9, 4.650097)).length() < 1e-4, "{:?}", pose.pos);
        let d = pose.target - pose.pos;
        assert!((d - Vec3::new(-0.023597 * 0.978148, 0.207912, 0.999722 * 0.978148)).length() < 1e-4, "{d:?}");
    }

    #[test]
    fn reader_gets_packets_on_an_ephemeral_port() {
        let (hold, port) = held_port();
        drop(hold);
        let mut r = TrackerReader { port, ..Default::default() };
        r.listen(true);
        assert!(r.is_open() && !r.busy);
        assert!(!r.tracking());
        let tx = UdpSocket::bind("127.0.0.1:0").unwrap();
        tx.send_to(&packet([0.0, 0.0, 0.0, 10.0, 5.0, 0.0]), ("127.0.0.1", port)).unwrap();
        tx.send_to(&packet([1.0, 2.0, 3.0, 30.0, 20.0, 4.0]), ("127.0.0.1", port)).unwrap();
        tx.send_to(&[1, 2, 3], ("127.0.0.1", port)).unwrap();
        for _ in 0..200 {
            r.read();
            if r.pose.yaw == 30.0 {
                break;
            }
            std::thread::sleep(Duration::from_millis(5));
        }
        assert_eq!((r.pose.yaw, r.pose.pitch, r.pose.x), (30.0, 20.0, 1.0));
        assert!(r.tracking());
        r.at = Some(Instant::now() - Duration::from_secs(1));
        assert!(!r.tracking(), "stale after TRACK_FRESH");
    }


    fn pose(yaw: f64, pitch: f64, roll: f64) -> Pose6 {
        Pose6 { yaw, pitch, roll, ..Default::default() }
    }

    #[test]
    fn shaping_recentres_dead_zones_inverts_and_clamps_the_lean() {
        let cfg = FilterCfg { smooth: 0.0, dead: 1.0, invert_yaw: false, invert_pitch: false, lean: true };
        let zero = Pose6 { x: 1.0, yaw: 10.0, ..Default::default() };
        let raw = Pose6 { x: 20.0, y: -1.0, z: 2.0, yaw: 40.0, pitch: 0.5, roll: -50.0 };
        let p = shape(&raw, &zero, &cfg);
        assert_eq!((p.yaw, p.pitch), (29.0, 0.0), "30 off the centre less the 1 degree dead zone; half a degree: none");
        assert_eq!((p.x, p.y, p.z, p.roll), (8.0, -1.0, 2.0, -30.0), "the lean and tilt clamped");
        assert_eq!(dead_zone(1.0, 1.0), 0.0);
        assert!((dead_zone(1.1, 1.0) - 0.1).abs() < 1e-9 && (dead_zone(-1.1, 1.0) + 0.1).abs() < 1e-9);
        assert_eq!(shape(&pose(-170.0, 0.0, 0.0), &pose(170.0, 0.0, 0.0), &FilterCfg { dead: 0.0, ..cfg }).yaw, 20.0);
        let inv = FilterCfg { invert_yaw: true, invert_pitch: true, dead: 0.0, ..cfg };
        let q = shape(&pose(30.0, 10.0, 0.0), &Pose6::default(), &inv);
        assert_eq!((q.yaw, q.pitch), (-30.0, -10.0));
        let flat = shape(&raw, &zero, &FilterCfg { lean: false, ..cfg });
        assert_eq!((flat.x, flat.y, flat.z, flat.roll), (0.0, 0.0, 0.0, 0.0), "lean and tilt off: turns only");
    }

    #[test]
    fn smoothing_eases_towards_the_pose_and_recentring_zeroes_it() {
        let cfg = FilterCfg { smooth: 0.08, dead: 0.0, ..Default::default() };
        let mut f = HeadFilter::default();
        assert_eq!(f.step(&pose(0.0, 0.0, 0.0), &cfg, 0.01).yaw, 0.0);
        let y = f.step(&pose(30.0, 0.0, 0.0), &cfg, 1.0 / 60.0).yaw;
        assert!((y - 30.0 * (1.0 - (-(1.0f64 / 60.0) / 0.08).exp())).abs() < 1e-3, "{y}");
        for _ in 0..60 {
            f.step(&pose(30.0, 0.0, 0.0), &cfg, 1.0 / 60.0);
        }
        assert!((f.step(&pose(30.0, 0.0, 0.0), &cfg, 1.0 / 60.0).yaw - 30.0).abs() < 0.01, "a second later it is there");
        let mut g = HeadFilter::default();
        g.step(&pose(0.0, 0.0, 0.0), &FilterCfg { smooth: 0.0, ..cfg }, 0.01);
        assert_eq!(g.step(&pose(30.0, 0.0, 0.0), &FilterCfg { smooth: 0.0, ..cfg }, 0.01).yaw, 30.0);
        f.recentre(&pose(30.0, 5.0, 0.0));
        let c = f.step(&pose(30.0, 5.0, 0.0), &cfg, 0.01);
        assert_eq!((c.yaw, c.pitch), (0.0, 0.0), "recentred: the head as it is looks straight ahead, at once");
    }

    #[test]
    fn the_choice_of_tracker_follows_global_settings_unless_chosen_here() {
        use iq_sgwplay::headtracker::Kind;
        assert_eq!(source_of("auto", false, None), Source::Off, "nothing chosen anywhere: off");
        assert_eq!(source_of("auto", false, Some(Kind::Webcam)), Source::Webcam, "Global settings: the webcam on");
        assert_eq!(source_of("auto", false, Some(Kind::IrTracker)), Source::IrTracker);
        assert_eq!(source_of("auto", true, None), Source::Program, "an older file's Head tracker ON");
        assert_eq!(source_of("off", true, Some(Kind::Webcam)), Source::Off, "chosen here: it rules");
        assert_eq!(source_of("ir-clip", false, None), Source::IrClip);
        for k in SOURCE_KEYS {
            let s = Settings { head_source: k.into(), ..Default::default() };
            assert_eq!(source(&s), source_of(k, false, None));
        }
        for src in [Source::Webcam, Source::IrTracker, Source::IrClip] {
            assert!(src.kind().is_some(), "the suite can start it");
        }
        assert!(Source::Program.kind().is_none() && Source::Off.kind().is_none());
    }

    #[test]
    fn recorded_poses_over_udp_turn_the_first_person_view_and_silence_gives_it_back() {
        let trace: Vec<[f64; 7]> = include_str!("../../../tools/head_poses.csv")
            .lines()
            .filter(|l| !l.starts_with('#') && !l.starts_with("t,") && !l.is_empty())
            .map(|l| {
                let v: Vec<f64> = l.split(',').map(|x| x.parse().unwrap()).collect();
                [v[0], v[1], v[2], v[3], v[4], v[5], v[6]]
            })
            .collect();
        assert_eq!(trace.len(), 101);
        let (hold, port) = held_port();
        drop(hold);
        let mut r = TrackerReader { port, ..Default::default() };
        r.listen(true);
        let tx = UdpSocket::bind("127.0.0.1:0").unwrap();
        let cfg = FilterCfg::default();
        let stick_yaw = 0.3f32;
        let mut last = None;
        for row in &trace {
            tx.send_to(&packet([row[1], row[2], row[3], row[4], row[5], row[6]]), ("127.0.0.1", port)).unwrap();
            let mut got = false;
            for _ in 0..200 {
                r.read();
                if (r.pose.yaw - row[4]).abs() < 1e-9 && r.tracking() {
                    got = true;
                    break;
                }
                std::thread::sleep(Duration::from_millis(1));
            }
            assert!(got, "the pose at t {} arrived", row[0]);
            r.update_head(&cfg, 0.02, false);
            let h = r.head.expect("tracking: a head pose");
            let (yaw, pitch) = crate::headset::tracker_view(stick_yaw, h.yaw as f32, h.pitch as f32, crate::headset::GAIN);
            last = Some((h, yaw, pitch));
        }
        let (h, yaw, pitch) = last.unwrap();
        assert!((h.yaw - 39.5).abs() < 1.0, "{h:?}");
        assert!((h.pitch + 9.5).abs() < 1.0 && (h.roll - 7.5).abs() < 1.0 && (h.x - 3.0).abs() < 0.2, "{h:?}");
        let want_yaw = crate::headset::tracker_view(stick_yaw, h.yaw as f32, 0.0, crate::headset::GAIN).0;
        assert!((yaw - want_yaw).abs() < 1e-6 && (yaw - stick_yaw).to_degrees() > 80.0, "the gain turns 40 degrees of head ~95 of view: {}", (yaw - stick_yaw).to_degrees());
        assert!(pitch.to_degrees() < -10.0, "looking down: {}", pitch.to_degrees());
        r.update_head(&cfg, 0.02, true);
        assert!(r.head.unwrap().yaw.abs() < 1e-9);
        r.at = Some(Instant::now() - Duration::from_secs(1));
        r.update_head(&cfg, 0.02, false);
        assert!(r.head.is_none(), "quiet: the stick and the mouse look again");
        r.listen(false);
    }

    #[test]
    fn both_sticks_pressed_in_recentre_the_head_tracker() {
        use crate::bindings::jb;
        for scheme in ["simple", "full"] {
            let mut m = vu_sim::match_::Match::new(2, 0);
            let mut g = crate::pad::Gamepad::new(0);
            g.scheme = scheme.into();
            g.camera_on_l3 = false;
            g.press(&mut m, jb::LEFT_STICK);
            assert_eq!(g.press(&mut m, jb::RIGHT_STICK), "recentre", "{scheme}");
            assert_eq!(g.release(&mut m, jb::RIGHT_STICK), "", "{scheme}: no replay on letting go");
            g.release(&mut m, jb::LEFT_STICK);
            assert!(!g.l3_down && !g.r3_down && !g.sticks_chord);
        }
    }

    #[test]
    fn off_opens_no_socket_and_busy_says_so() {
        let (hold, port) = held_port();
        let mut r = TrackerReader { port, ..Default::default() };
        r.listen(false);
        assert!(!r.is_open() && !r.busy, "off: nothing bound, nothing reported even though the port is taken");
        assert_eq!(r.status(), "OFF (no network port opened)");
        r.listen(true);
        assert!(!r.is_open() && r.busy);
        assert_eq!(r.status(), format!("ON, but port {port} is in use by another program"));
        drop(hold);
        r.listen(true);
        assert!(r.is_open() && !r.busy);
        assert_eq!(r.status(), format!("ON: head poses read on this computer's port {port}"));
        r.listen(false);
        assert!(!r.is_open(), "switched off: the socket is closed");
        UdpSocket::bind(("127.0.0.1", port)).expect("the port is free again");
    }
}
