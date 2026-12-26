// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use iq_vision::calib::{self, calibrate, CalibError, Surface};
use iq_vision::camera::{decode_mjpeg, decode_yuyv, encode_yuyv, Camera, CameraError, PictureCamera, SyntheticCamera};
use iq_vision::geom::{parallax_ground, Homography, Pt};
use iq_vision::image::{Gray, Rgb};
use iq_vision::ownership::{self, Ownership};
use iq_vision::status::{light_hint, CameraState, CameraStatus, LightHint, Steadiness};
use std::path::{Path, PathBuf};

fn scratch(tag: &str) -> PathBuf {
    let d = std::env::temp_dir().join(format!("iq_vision-{tag}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).unwrap();
    d
}

#[test]
fn homography_maps_the_four_points_and_inverts() {
    let src = [Pt::new(10.0, 20.0), Pt::new(600.0, 40.0), Pt::new(630.0, 470.0), Pt::new(-5.0, 440.0)];
    let dst = [Pt::new(0.0, 0.0), Pt::new(800.0, 0.0), Pt::new(800.0, 800.0), Pt::new(0.0, 800.0)];
    let h = Homography::from_points(&src, &dst).unwrap();
    for i in 0..4 {
        assert!(h.apply(src[i]).dist(dst[i]) < 1e-6);
    }
    let inv = h.inverse().unwrap();
    let p = Pt::new(321.0, 123.0);
    assert!(inv.apply(h.apply(p)).dist(p) < 1e-6);
    let bad = [Pt::new(0.0, 0.0), Pt::new(1.0, 1.0), Pt::new(2.0, 2.0), Pt::new(0.0, 5.0)];
    assert!(Homography::from_points(&bad, &dst).is_none());
}

#[test]
fn parallax_takes_a_tall_top_back_towards_the_centre() {
    let seen = Pt::new(300.0, 0.0);
    let g = parallax_ground(seen, Pt::new(0.0, 0.0), 700.0, 95.0);
    assert!((seen.x - g.x - 40.7).abs() < 0.1, "{g:?}");
}

#[test]
fn calibration_core_and_its_plain_refusals() {
    let corners = [Pt::new(100.0, 60.0), Pt::new(540.0, 70.0), Pt::new(600.0, 450.0), Pt::new(40.0, 440.0)];
    let c = calibrate("/dev/video9", Surface::CardTable { north: 0 }, corners, (640, 480), 800.0, 800.0, 750.0).unwrap();
    assert!(c.table_point(corners[2]).dist(Pt::new(800.0, 800.0)) < 1e-6);
    assert!(c.picture_point(Pt::new(0.0, 800.0)).dist(corners[3]) < 1e-6);
    assert!(c.drift_mm(&corners) < 1e-6);
    let moved = [Pt::new(104.0, 60.0), corners[1], corners[2], corners[3]];
    assert!(c.drift_mm(&moved) > 2.0);
    assert_eq!(c.seat_of(Pt::new(400.0, 50.0)), Some(0));
    assert_eq!(c.seat_of(Pt::new(750.0, 400.0)), Some(1));
    assert_eq!(c.seat_of(Pt::new(400.0, 760.0)), Some(2));
    assert_eq!(c.seat_of(Pt::new(30.0, 400.0)), Some(3));

    let crossed = [corners[0], corners[2], corners[1], corners[3]];
    let e = calibrate("x", Surface::ChessBoard, crossed, (640, 480), 400.0, 400.0, 0.0).unwrap_err();
    assert_eq!(e, CalibError::NotAQuad);
    let tiny = [Pt::new(0.0, 0.0), Pt::new(50.0, 0.0), Pt::new(50.0, 50.0), Pt::new(0.0, 50.0)];
    assert!(matches!(calibrate("x", Surface::ChessBoard, tiny, (640, 480), 400.0, 400.0, 0.0), Err(CalibError::TooSmall { .. })));
    assert_eq!(calibrate("x", Surface::ChessBoard, corners, (640, 480), 0.0, 400.0, 0.0).unwrap_err(), CalibError::BadSize);
    assert!(CalibError::NotAQuad.to_string().starts_with("The four corners"));

    let d = scratch("calib");
    let env = |k: &str| (k == "XDG_CONFIG_HOME").then(|| d.display().to_string());
    let p = calib::path_with(&env).unwrap();
    assert!(p.starts_with(&d) && p.ends_with("sgw/analog_table.toml"));
    calib::save(&p, &c).unwrap();
    assert_eq!(calib::load(&p).unwrap(), c);
    let home_env = |k: &str| (k == "HOME").then(|| "/scratch/home".to_string());
    assert_eq!(calib::path_with(&home_env).unwrap(), Path::new("/scratch/home/.config/sgw/analog_table.toml"));
    std::fs::remove_dir_all(&d).unwrap();
}

#[test]
fn yuyv_and_mjpeg_decode() {
    let mut img = Rgb::new(8, 2, [0, 0, 0]);
    for (i, px) in img.data.chunks_exact_mut(3).enumerate() {
        px.copy_from_slice(&[(i * 15) as u8, 128, (255 - i * 15) as u8]);
    }
    let back = decode_yuyv(&encode_yuyv(&img), 8, 2).unwrap();
    let worst = img.data.iter().zip(&back.data).map(|(a, b)| (*a as i32 - *b as i32).abs()).max().unwrap();
    assert!(worst <= 40, "chroma is shared by pixel pairs, so small error only: {worst}");
    assert!(decode_yuyv(&[0; 10], 8, 2).is_err());

    let jpg = std::fs::read(Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/data/two_colours.jpg")).unwrap();
    let rgb = decode_mjpeg(&jpg).unwrap();
    assert_eq!((rgb.width, rgb.height), (32, 16));
    let at = |x: usize, y: usize| &rgb.data[(y * 32 + x) * 3..(y * 32 + x) * 3 + 3];
    assert!(at(4, 8)[0] > 180 && at(4, 8)[2] < 80, "left is red: {:?}", at(4, 8));
    assert!(at(28, 8)[2] > 170 && at(28, 8)[0] < 80, "right is blue: {:?}", at(28, 8));
    assert!(matches!(decode_mjpeg(b"not a jpeg"), Err(CameraError::BadFrame(_))));
}

#[test]
fn test_cameras_play_pictures_and_rendered_frames() {
    let d = scratch("frames");
    for i in 0..3u8 {
        std::fs::write(d.join(format!("f{i}.png")), Gray::new(4, 3, i * 50).to_png()).unwrap();
    }
    std::fs::write(d.join("notes.txt"), "ignored").unwrap();
    let mut cam = PictureCamera::from_folder(&d, false).unwrap();
    assert_eq!((cam.info().width, cam.info().height), (4, 3));
    let seen: Vec<u8> = (0..3).map(|_| cam.grab().unwrap().to_rgb().unwrap().data[0]).collect();
    assert_eq!(seen, vec![0, 50, 100]);
    assert_eq!(cam.grab().unwrap_err(), CameraError::End);
    std::fs::remove_dir_all(&d).unwrap();

    let mut syn = SyntheticCamera::new(2, 2, |n| (n < 2).then(|| Rgb::new(2, 2, [n as u8, 0, 0])));
    assert_eq!(syn.grab().unwrap().sequence, 0);
    assert_eq!(syn.grab().unwrap().data[0], 1);
    assert!(syn.grab().is_err());
}

fn fake_proc(root: &Path, procs: &[(u32, u32, &str, &[&str])]) {
    for (pid, ppid, name, fds) in procs {
        let p = root.join(pid.to_string());
        std::fs::create_dir_all(p.join("fd")).unwrap();
        std::fs::write(p.join("comm"), format!("{name}\n")).unwrap();
        std::fs::write(p.join("stat"), format!("{pid} ({name} x) S {ppid} 1 1 0")).unwrap();
        for (i, dev) in fds.iter().enumerate() {
            std::os::unix::fs::symlink(dev, p.join("fd").join(i.to_string())).unwrap();
        }
    }
}

#[test]
fn the_head_trackers_camera_is_refused_with_a_plain_message() {
    let d = scratch("own");
    let (proc_root, tracker) = (d.join("proc"), d.join("headtracker"));
    std::fs::create_dir_all(&tracker).unwrap();
    fake_proc(&proc_root, &[(40, 1, "run-headtracker", &[]), (41, 40, "tracker", &["/dev/video91"]), (50, 1, "viewer", &["/dev/video92"])]);
    std::fs::write(tracker.join("pids"), "run-headtracker 40\n").unwrap();
    std::fs::write(tracker.join("kind"), "webcam\n").unwrap();
    let v91 = Path::new("/dev/video91");
    let v92 = Path::new("/dev/video92");
    let v93 = Path::new("/dev/video93");
    assert_eq!(ownership::check(v91, &proc_root, Some(&tracker)), Ownership::HeadTracker);
    assert_eq!(ownership::check(v92, &proc_root, Some(&tracker)), Ownership::OtherProgram { pid: 50, name: "viewer".into() });
    assert_eq!(ownership::check(v93, &proc_root, Some(&tracker)), Ownership::Free, "the tracker holds another camera");
    let starting = d.join("proc2");
    fake_proc(&starting, &[(40, 1, "run-headtracker", &[])]);
    assert_eq!(ownership::check(v93, &starting, Some(&tracker)), Ownership::HeadTracker);
    std::fs::write(tracker.join("kind"), "ir-tracker\n").unwrap();
    assert_eq!(ownership::check(v93, &starting, Some(&tracker)), Ownership::Free);
    std::fs::write(tracker.join("kind"), "webcam\n").unwrap();
    assert_eq!(ownership::check(v93, &d.join("proc-empty"), Some(&tracker)), Ownership::Free);
    assert!(CameraError::UsedByHeadTracker.to_string().contains("head tracker is using the camera"));
    let env = |k: &str| (k == "XDG_DATA_HOME").then(|| "/scratch/data".to_string());
    assert_eq!(ownership::head_tracker_home_with(&env).unwrap(), Path::new("/scratch/data/sgw/headtracker"));
    std::fs::remove_dir_all(&d).unwrap();
}

#[test]
fn status_lines_light_hints_and_steadiness() {
    assert_eq!(light_hint(&Gray::new(10, 10, 20)), LightHint::TooDark);
    assert_eq!(light_hint(&Gray::new(10, 10, 120)), LightHint::Good);
    let mut glare = Gray::new(10, 10, 120);
    for i in 0..5 {
        glare.data[i] = 255;
    }
    assert_eq!(light_hint(&glare), LightHint::Glare);

    let mut s = CameraStatus { state: CameraState::Live, steady: true, ..Default::default() };
    assert_eq!(s.message(), "Watching the table");
    s.light = LightHint::Glare;
    assert!(s.message().contains("glare"));
    s.state = CameraState::UsedByHeadTracker;
    assert!(s.message().starts_with("The head tracker is using the camera"));
    s.state = CameraState::Moved { drift_mm: 4.2 };
    assert_eq!(s.message(), "The camera has moved (4 mm): please calibrate again");

    let mut st = Steadiness::default();
    let still = Gray::new(80, 60, 100);
    let steady: Vec<bool> = (0..7).map(|_| st.feed(&still)).collect();
    assert_eq!(steady, vec![false, false, false, false, false, true, true]);
    let mut half = Gray::new(80, 60, 100);
    for v in &mut half.data[..80 * 30] {
        *v = 160;
    }
    assert!(!st.feed(&half), "a change breaks the run");
    let mut st = Steadiness::default();
    let steady: Vec<bool> = (0..7).map(|i| st.feed(&Gray::new(80, 60, if i % 2 == 0 { 100 } else { 115 }))).collect();
    assert_eq!(steady, vec![false, false, false, false, false, true, true]);

    let mut seed = 12345u64;
    let mut noisy = |hand: Option<(usize, usize)>| {
        let mut g = Gray::new(640, 360, 0);
        for y in 0..g.height {
            for x in 0..g.width {
                seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
                let n = ((seed >> 33) % 17) as i32 - 8;
                let base = if (x / 40 + y / 40) % 2 == 0 { 90 } else { 150 };
                let v = match hand {
                    Some((hx, hy)) if (hx..hx + 60).contains(&x) && (hy..hy + 50).contains(&y) => 210,
                    _ => base + n,
                };
                g.data[y * g.width + x] = v.clamp(0, 255) as u8;
            }
        }
        g
    };
    let mut st = Steadiness::default();
    let steady: Vec<bool> = (0..7).map(|_| st.feed(&noisy(None))).collect();
    assert_eq!(steady, vec![false, false, false, false, false, true, true], "noise of 8 grey levels a pixel: {}", st.last_change);
    assert_eq!(st.still(), 7);
    assert!(!st.feed(&noisy(Some((300, 150)))), "a hand of 60 x 50 pixels breaks the run: {} cells", st.last_big);
    assert!(!st.feed(&noisy(Some((360, 150)))), "and moving: {} cells", st.last_big);
}

struct ControlCam {
    set: Vec<(iq_vision::Control, i32)>,
}

impl Camera for ControlCam {
    fn info(&self) -> iq_vision::CameraInfo {
        iq_vision::CameraInfo { source: "controls".into(), width: 4, height: 4, format: iq_vision::PixelFormat::Rgb }
    }
    fn grab(&mut self) -> Result<iq_vision::Frame, CameraError> {
        Err(CameraError::End)
    }
    fn set_control(&mut self, control: iq_vision::Control, value: i32) -> Result<(), iq_vision::ControlError> {
        match control {
            iq_vision::Control::AutoFocus => Err(iq_vision::ControlError::NotOffered),
            iq_vision::Control::AutoWhiteBalance => Err(iq_vision::ControlError::Refused("busy".into())),
            _ => {
                self.set.push((control, value));
                Ok(())
            }
        }
    }
}

#[test]
fn controls_default_to_not_offered_and_the_lock_says_which_failed() {
    use iq_vision::{Control, ControlError, SharedCamera};
    let mut plain = PictureCamera::new("plain", vec![Rgb::new(4, 4, [0, 0, 0])], true);
    assert_eq!(plain.set_control(Control::ExposureAuto, 0), Err(ControlError::NotOffered));
    let r = plain.lock_automatics();
    assert_eq!(r.iter().map(|c| c.control).collect::<Vec<_>>(), Control::AUTOMATICS.to_vec());
    assert!(r.iter().all(|c| c.outcome == Err(ControlError::NotOffered) && c.words() == "not offered by this camera"));
    let mut shared = SharedCamera::new(Box::new(ControlCam { set: vec![] }));
    let mut other = shared.clone();
    let r = other.lock_automatics();
    assert!(r[0].locked() && r[0].control == Control::ExposureAuto);
    assert_eq!(r[1].outcome, Err(ControlError::Refused("busy".into())));
    assert!(r[1].words().contains("refused"));
    assert_eq!(r[2].outcome, Err(ControlError::NotOffered));
    assert_eq!(shared.set_control(Control::ExposureAuto, 1), Ok(()));
    assert_eq!(shared.info().source, "controls");
    assert_eq!(Control::AutoWhiteBalance.name(), "automatic white balance");
}

fn test_face(c: iq_vision::cards::CardId, w: usize, h: usize) -> Gray {
    let mut g = Gray::new(w, h, 230);
    for k in 0..6usize {
        let x = (c.0 as usize * 7 + k * 13) % (w - 4);
        let y = (c.0 as usize * 5 + k * 29) % (h - 4);
        for dy in 0..4 {
            for dx in 0..4 {
                g.set(x + dx, y + dy, 20);
            }
        }
    }
    g
}

#[test]
fn a_deck_saves_whole_and_loads_back_and_a_partial_deck_is_a_clean_error() {
    use iq_vision::cards::{self, CardId, Deck, DeckError};
    assert_eq!((cards::FACE_W, cards::FACE_H), (100, 140));
    let d = scratch("deck");
    let env = |k: &str| (k == "XDG_CONFIG_HOME").then(|| d.join("cfg").display().to_string());
    let dir = cards::deck_dir_with(&env).unwrap();
    assert_eq!(dir, d.join("cfg").join("sgw").join("card_deck"));
    assert!(matches!(Deck::load(&dir), Err(DeckError::Missing(_))));
    let mut deck = Deck::default();
    for c in CardId::all().take(20) {
        deck.learn(c, &test_face(c, cards::FACE_W, cards::FACE_H));
    }
    assert!(matches!(deck.save(&dir), Err(DeckError::Partial { ref missing }) if missing.len() == 32));
    assert!(!dir.exists());
    for c in CardId::all().skip(20) {
        deck.learn(c, &test_face(c, cards::FACE_W, cards::FACE_H));
    }
    assert!(deck.complete());
    deck.save(&dir).unwrap();
    assert!(!d.join("cfg/sgw/card_deck.new").exists() && !d.join("cfg/sgw/card_deck.old").exists());
    let back = Deck::load(&dir).unwrap();
    assert_eq!(back.len(), 52);
    for c in CardId::all() {
        assert_eq!(back.face(c), deck.face(c), "{}", c.code());
    }
    let qh = CardId::parse("QH").unwrap();
    let all: Vec<CardId> = CardId::all().collect();
    assert_eq!(cards::match_card(deck.face(qh).unwrap(), &all, &back).best(), Some(qh));
    deck.save(&dir).unwrap();
    assert_eq!(std::fs::read_dir(&dir).unwrap().count(), 52);
    let small = d.join("small");
    std::fs::create_dir_all(&small).unwrap();
    for c in CardId::all() {
        std::fs::write(small.join(format!("{}.png", c.code())), test_face(c, 50, 70).to_png()).unwrap();
    }
    let old = Deck::load(&small).unwrap();
    assert_eq!(old.face(qh).map(|g| (g.width, g.height)), Some((100, 140)));
    assert_eq!(cards::match_card(&test_face(qh, 50, 70).resized(60, 84), &all, &old).best(), Some(qh));
    std::fs::remove_file(small.join("2C.png")).unwrap();
    assert!(matches!(Deck::load(&small), Err(DeckError::Partial { ref missing }) if missing == &vec![CardId::parse("2C").unwrap()]));
    std::fs::write(small.join("2C.png"), b"not a picture").unwrap();
    assert!(matches!(Deck::load(&small), Err(DeckError::Bad(_))));
    assert!(DeckError::Partial { missing: vec![qh] }.to_string().contains("51 of 52"));
    let _ = std::fs::remove_dir_all(&d);
}
