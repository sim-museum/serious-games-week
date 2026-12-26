// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use racer_view::band;
use racer_view::hud::*;

const SIZES: [(usize, usize); 13] = [(1920, 1080), (1280, 800), (1280, 720), (960, 560), (3440, 1440), (2560, 1080), (1024, 768), (1280, 960), (800, 600),
    (1056, 864), (960, 497), (704, 576), (640, 480)];
const KS: [f32; 6] = [0.8, 0.9, 1.0, 1.25, 1.6, 2.0];
const HINTS: [&str; 4] = ["I or left arrow: instant replay   -   Esc to leave", "Y on the gamepad: instant replay   -   Esc to leave",
    "Wheel: button 12: instant replay   -   Esc to leave", "Curva Grande"];

fn hud(nai: usize, me: usize, long: bool, band: bool) -> Hud {
    let ids: Vec<i64> = { let mut v: Vec<i64> = (1..=nai as i64).collect(); v.insert(me.min(nai), 0); v };
    let drivers: Vec<String> = (1..=nai).map(|i| if long { format!("Driver {i} (Cooper-Maserati)") } else { default_drivers().get(i - 1).cloned().unwrap_or(format!("J Driver{i}")) }).collect();
    Hud {
        kmh: 288.0, rpm: 10500.0, revlim: REV_LIMIT, gear: 4, is_race: nai > 0, go: true, t: 40.0, lap_t0: 14.0, laps: 0, laps_r: 2, nai, lap_len: 5757.0,
        secs: vec![0.0, 1971.0, 2720.0, 3772.0, 4905.0], sec_now: vec![61.2, f64::NAN, f64::NAN, f64::NAN, f64::NAN], sec_last: vec![f64::NAN; 5],
        sec_dnow: vec![-0.25, f64::NAN, f64::NAN, f64::NAN, f64::NAN], sec_dlast: vec![f64::NAN; 5], sec_best: vec![f64::NAN; 5], lasts: 100.0, delta: -1.27, dvalid: true,
        stand: ids.iter().enumerate().map(|(i, id)| (*id, 1.0 - 0.01 * i as f64)).collect(), drivers, band,
        steady: Some("Auto shift: press Y on the gamepad to shift yourself".into()), notice: Some("Automatic shifting on".into()),
        fps: Some("144 fps 6.9 ms (max 22)".into()), label: "Annemarie: Brabham".into(), label_rgb: Some((0.9, 0.62, 0.0)), you: "Annemarie".into(),
        ..Default::default()
    }
}

fn assert_apart(what: &str, boxes: &[(String, Rect)]) {
    for (i, (a, ra)) in boxes.iter().enumerate() {
        for (b, rb) in &boxes[i + 1..] { assert!(!overlaps(*ra, *rb), "{what}: {a} {ra:?} overlaps {b} {rb:?}"); }
    }
}

fn inside(r: Rect, o: Rect) -> bool { r[0] >= o[0] - 0.5 && r[1] >= o[1] - 0.5 && r[0] + r[2] <= o[0] + o[2] + 0.5 && r[1] + r[3] <= o[1] + o[3] + 0.5 }

fn overlay_boxes(w: f32, hh: f32, f: &Font, h: &Hud) -> Vec<(String, Rect)> {
    let mut v: Vec<(String, Rect)> = notes_rects(w, hh, f, h).into_iter().enumerate().map(|(i, n)| (format!("note {i}"), n.0)).collect();
    if let Some(r) = fps_rect(w, hh, f, h) { v.push(("fps".into(), r)); }
    v
}

#[test]
fn classic_boxes_never_overlap() {
    let f = Font::load();
    let mut smallest = (f32::MAX, String::new());
    for (w, hh) in SIZES {
        let (w, hh) = (w as f32, hh as f32);
        for nai in [0usize, 6, 8, 21] {
            for me in [0usize, 3, nai] {
                for long in [false, true] {
                    for hint in HINTS.iter().map(|s| Some(s.to_string())).chain([None]) {
                        for (dvalid, board) in [(true, false), (false, true)] {
                            let h = Hud { seg_name: hint.clone(), dvalid, board, ..hud(nai, me, long, false) };
                            let l = classic_layout(w, hh, &f, &h);
                            let what = format!("{w}x{hh} field {nai} you P{} long {long} hint {hint:?} delta {dvalid}", me.min(nai) + 1);
                            let band_r = [0.0, 0.0, w, l.band_h];
                            let mut inb = vec![("laps".to_string(), l.laps)];
                            if let Some(r) = l.timing { inb.push(("timing".into(), r)); }
                            if let Some(r) = l.stand { inb.push(("standings".into(), r)); }
                            if let Some(r) = l.delta { inb.push(("delta".into(), r)); }
                            if let Some(s) = &l.seg {
                                inb.push(("middle text".into(), s.rect));
                                if s.sc < smallest.0 { smallest = (s.sc, what.clone()); }
                                assert!(w < 960.0 || s.sc >= 0.5, "{what}: the middle text drawn at {:.2}", s.sc);
                            }
                            assert_eq!(l.seg.is_some(), hint.is_some(), "{what}: the middle text has a place");
                            for (n, r) in &inb { assert!(inside(*r, band_r), "{what}: {n} {r:?} outside the band {band_r:?}"); }
                            let mut all = inb.clone();
                            for (n, r) in [("speed", l.speed), ("rpm", l.rpm), ("gear", l.gear), ("gear lamp", l.gear_lamp)] { all.push((n.into(), r)); }
                            all.extend(overlay_boxes(w, hh, &f, &h));
                            if board { all.push(("leaderboard".into(), board_place(w, hh, &f, &h).0)); }
                            for (n, r) in &all { assert!(inside(*r, [0.0, 0.0, w, hh]), "{what}: {n} {r:?} outside the window"); }
                            assert_apart(&what, &all);
                            if nai > 0 { let p = me.min(nai); assert!(l.first <= p && p < l.first + l.nrows, "{what}: your row {p} not in rows {}..{}", l.first, l.first + l.nrows); }
                        }
                    }
                }
            }
        }
    }
    eprintln!("smallest middle text: {:.2} at {}", smallest.0, smallest.1);
}

fn paints_only_free(what: &str, base: &Canvas, with: &Canvas) -> usize {
    let mut n = 0;
    for y in 0..base.h { for x in 0..base.w {
        let (a, b) = (base.at(x, y), with.at(x, y));
        if a == b { continue; }
        n += 1;
        assert!(a[3] == 0.0 || (a[0] == 0.0 && a[1] == 0.0 && a[2] == 0.0), "{what}: ({x}, {y}) was drawn {a:?} and is painted over {b:?}");
    } }
    n
}

#[test]
fn classic_hint_notes_delta_and_board_paint_only_free_pixels() {
    let f = Font::load();
    for (w, hh) in [(1920, 1080), (1280, 720), (960, 560), (1280, 960), (800, 600), (960, 497)] {
        for nai in [0usize, 6, 8, 21] {
            for me in [0usize, nai] {
                let base = Hud { dvalid: false, steady: None, notice: None, ..hud(nai, me, nai == 8, false) };
                let pic = |h: &Hud| { let mut c = Canvas::new(w, hh); draw(&mut c, &f, h); c };
                let b = pic(&base);
                let nolab = Hud { label: String::new(), ..base.clone() };
                let b0 = pic(&nolab);
                for hint in HINTS {
                    let what = format!("{w}x{hh} field {nai} hint {hint:?}");
                    let n = paints_only_free(&what, &b0, &pic(&Hud { seg_name: Some(hint.into()), ..nolab.clone() }));
                    assert!(n > 0, "{what}: drawn");
                }
                let what = format!("{w}x{hh} field {nai}");
                assert!(paints_only_free(&format!("{what} notes"), &b, &pic(&Hud { steady: base.clone().steady.or(Some("Auto shift: press G to shift yourself".into())), notice: Some("Automatic shifting on".into()), ..base.clone() })) > 0);
                assert!(paints_only_free(&format!("{what} delta"), &b, &pic(&Hud { dvalid: true, ..base.clone() })) > 0);
                if nai > 0 { assert!(paints_only_free(&format!("{what} leaderboard"), &b, &pic(&Hud { board: true, ..base.clone() })) > 0); }
            }
        }
    }
}

#[test]
fn the_release_check_pictures() {
    let f = Font::load();
    for (nai, me) in [(6usize, 6usize), (8, 8)] {
        let h = Hud { seg_name: Some(HINTS[0].into()), go: false, done: true, dvalid: false, notice: None, fps: None, label: String::new(), ..hud(nai, me, false, false) };
        let l = classic_layout(1280.0, 720.0, &f, &h);
        let s = l.seg.as_ref().unwrap();
        assert!(!overlaps(s.rect, l.stand.unwrap()) && l.first + l.nrows == nai + 1, "{nai}: {:?} {:?} rows {}..{}", s.rect, l.stand, l.first, l.first + l.nrows);
        assert!(s.sc >= 0.75, "{nai}: the hint at {:.2}", s.sc);
        assert!(!overlaps(notes_rects(1280.0, 720.0, &f, &h)[0].0, l.speed));
    }
}

#[test]
fn band_layout_boxes_never_overlap() {
    let f = Font::load();
    for (w, hh) in SIZES { for k in KS {
        let (wf, hf) = (w as f32, hh as f32);
        let bh = band::height(hh) as f32;
        let l = band::layout_k(wf, bh, k);
        let tk = TextK(k);
        let what = format!("{w}x{hh} text {k}");
        let boxes: Vec<(String, Rect)> = [("circles", l.circ), ("pos", l.pos), ("rev counter", l.tach), ("mirror", l.mirror), ("middle", l.mid), ("timing", l.timing), ("map", l.map)]
            .into_iter().map(|(n, r)| (n.to_string(), r)).collect();
        for (n, r) in &boxes { assert!(inside(*r, [0.0, 0.0, wf, bh]), "{what}: {n} {r:?} outside the band"); }
        assert_apart(&what, &boxes);
        for label in ["", "side2: Lotus", "Annemarie-Christine: Mercedes-Benz W196 SL"] {
            let h = Hud { label: label.into(), text_k: tk, ..hud(6, 3, true, true) };
            let rows: Vec<(&str, String)> = ["CURRENT:", "SECTOR 1:", "SELF SPLIT:", "BEST SPLIT:", ""].iter().map(|l| (*l, "-0:00.000".to_string())).collect();
            let t = band::timing_texts(&f, l.timing, &h, &rows);
            assert_eq!(t.len(), rows.len() + (!label.is_empty()) as usize, "{what} {label:?}");
            let lines: Vec<(String, Rect)> = t.iter().map(|(n, r, _)| (n.clone(), *r)).collect();
            for (n, r) in &lines { assert!(r[1] >= l.timing[1] - 0.5 && r[1] + r[3] <= l.timing[1] + l.timing[3] + 0.5, "{what} {label:?}: {n} {r:?} outside the timing box {:?}", l.timing); }
            if !label.is_empty() { assert!(inside(lines[0].1, l.timing), "{what} {label:?}: the label {:?} outside the timing box {:?}", lines[0].1, l.timing); }
            assert_apart(&format!("{what} timing {label:?}"), &lines);
            if !label.is_empty() { assert!(lines[0].1[1] < lines[1].1[1] && t[0].2 >= 0.4 * t[1].2, "{what} {label:?}: the label above CURRENT, readable ({:.2})", t[0].2); }
        }
        for nai in [0usize, 6, 21] {
            for hidden in [false, true] {
                let h = Hud { band_hidden: hidden, board: nai > 0, text_k: tk, ..hud(nai, nai / 2, true, true) };
                let mut all = overlay_boxes(wf, hf, &f, &h);
                if h.board { all.push(("leaderboard".into(), board_place(wf, hf, &f, &h).0)); }
                let top = if hidden { 0.0 } else { bh };
                for (n, r) in &all { assert!(inside(*r, [0.0, top, wf, hf - top]), "{what} field {nai} hidden {hidden}: {n} {r:?} outside the 3D view under the band"); }
                assert_apart(&format!("{what} field {nai} hidden {hidden}"), &all);
            }
        }
    } }
}

#[test]
fn the_rev_counter_words_never_overlap() {
    let f = Font::load();
    let folders = ["brabham", "brm", "c07", "c08", "coventry", "eagle", "ferrari", "lotus", "murasama"];
    let places: Vec<(String, (f64, f64))> = folders.iter().map(|d| (d.to_string(), band::lamp_at(d))).chain([("default".to_string(), (45.0, 0.51))]).collect();
    for (w, hh) in SIZES { for k in KS {
        let l = band::layout_k(w as f32, band::height(hh) as f32, k);
        let b = l.tach;
        let r = b[2].min(b[3]) / 2.0;
        let dial = [b[0] + b[2] / 2.0 - 0.88 * r, b[1] + b[3] / 2.0 - 0.88 * r, 1.76 * r, 1.76 * r];
        for (car, at) in &places {
            for lamp in [0u8, 1, 3] {
                for (gear, kmh, manual, pct) in [(0i64, 0.0, false, 100), (4, 288.0, true, 45), (2, 88.0, false, -1)] {
                    let h = Hud { lamp, lamp_at: *at, brkpct: pct, gear, kmh, manual, revlim: REV_LIMIT, text_k: TextK(k), ..Default::default() };
                    let t = band::tach_texts(&f, b, &h);
                    let what = format!("{w}x{hh} text {k} {car} {at:?} lamp {lamp} gear {gear} {kmh} km/h");
                    let boxes: Vec<(String, Rect)> = t.rects.iter().map(|(n, r)| (n.to_string(), *r)).collect();
                    for (n, q) in &boxes { assert!(inside(*q, dial), "{what}: {n} {q:?} off the dial {dial:?}"); }
                    assert_apart(&what, &boxes);
                }
            }
        }
    } }
}

#[test]
fn the_band_and_the_messages_follow_the_text_size() {
    let f = Font::load();
    let (w, hh) = (1280usize, 720usize);
    let bh = band::height(hh) as f32;
    let rows: Vec<(&str, String)> = ["CURRENT:", "SECTOR 1:", "SELF SPLIT:", "BEST SPLIT:", ""].iter().map(|l| (*l, "-0:00.000".to_string())).collect();
    let at = |k: f32| {
        let h = Hud { text_k: TextK(k), wrecked: true, ..hud(6, 3, false, true) };
        let l = band::layout_k(w as f32, bh, k);
        let t = band::tach_texts(&f, l.tach, &h);
        let ts = band::timing_scale(&f, l.timing, &h, &rows);
        (l, t.rpm.2, t.speed.2, ts, msg_scale(w as f32, &f, &h, &[WRECK_TEXT, WRECK_WAY]), h)
    };
    let (l1, rpm1, sp1, ts1, m1, h1) = at(1.0);
    let l0 = band::layout(w as f32, bh);
    assert_eq!(format!("{l1:?}"), format!("{l0:?}"), "1.0 is the layout as before");
    assert_eq!(m1, 1.0);
    let rpm_px = |sc: f32| sc * f.lineh;
    eprintln!("1280x720 at 1.0: RPM {:.1} px, speed {sp1:.2}, timing {ts1:.2}", rpm_px(rpm1));
    let mut last = (0.0f32, 0.0f32, 0.0f32);
    for k in KS {
        let (l, rpm, sp, ts, m, h) = at(k);
        eprintln!("  {k}: RPM {:.1} px, speed {sp:.2}, timing {ts:.2} (box {:.0} px wide, was {:.0}), notice {m:.2}", rpm_px(rpm), l.timing[2], l1.timing[2]);
        assert!(rpm >= last.0 && ts >= last.1 && m >= last.2, "{k}: the words never get smaller with a larger size");
        last = (rpm, ts, m);
        if k < 1.0 { assert!(rpm < rpm1 && ts < ts1 && m < m1, "{k}: Smaller draws them smaller"); }
        if k > 1.0 {
            assert!(rpm >= 1.2 * rpm1 && ts >= 1.2 * ts1 && m >= 1.2, "{k}: Bigger draws the rev counter's, the timing box's and the notice's words larger");
            assert!(l.mirror[2] >= 2.0 * l.mirror[3], "{k}: the rear view stays twice as wide as tall");
            let pic = |h: &Hud| { let mut c = Canvas::new(w, bh as usize); band::draw(&mut c, &f, seg_font(), h, None); c.rgba8() };
            assert!(pic(&h) != pic(&h1), "{k}: the band is drawn at the size");
            let ov = |h: &Hud| { let mut c = Canvas::new(w, hh); draw_overlay(&mut c, &f, h); c.rgba8() };
            assert!(ov(&h) != ov(&h1), "{k}: the notice is drawn at the size");
        }
    }
    assert_eq!(parse_text_size(Some("1.25")), 1.25);
    for bad in [None, Some(""), Some("x"), Some("9"), Some("NaN")] { assert_eq!(parse_text_size(bad), 1.0, "{bad:?}"); }
}


