// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use kramnik::{Color, Game, Mode};
use kramnik_ui::App;
use kramnik_ui::board3d::Scene;

const W: f32 = 860.0;
const H: f32 = 900.0;

fn sq(name: &str) -> usize {
    let b = name.as_bytes();
    (7 - (b[1] - b'1') as usize) * 8 + (b[0] - b'a') as usize
}

fn app3d() -> App {
    let mut a = App::new();
    a.game = Game::new(Mode::Human, Color::W);
    a.set_board_style(true);
    a.scene.set_position(scene_board(&a), None, true);
    a
}

fn scene_board(a: &App) -> [u8; 64] {
    let mut b = [0u8; 64];
    for (i, p) in b.iter_mut().enumerate() {
        *p = a.game.board[i].map_or(0, |p| {
            let k = match p.kind {
                kramnik::Kind::P => 1,
                kramnik::Kind::N => 2,
                kramnik::Kind::B => 3,
                kramnik::Kind::R => 4,
                kramnik::Kind::Q => 5,
                kramnik::Kind::K => 6,
            };
            k + if p.color == Color::B { 6 } else { 0 }
        });
    }
    b
}

fn click(a: &mut App, name: &str, z: f32) {
    let (x, y) = a.scene.pixel_of(sq(name), z, W, H);
    a.pointer3d(0, 0, x, y, W, H);
    a.pointer3d(1, 0, x, y, W, H);
}

#[test]
fn picking_finds_every_square_from_both_sides() {
    hermetic_home();
    for white in [true, false] {
        let mut a = app3d();
        a.scene.set_position(scene_board(&a), None, white);
        for i in 0..64 {
            let z = if a.scene.board[i] != 0 { 0.3 } else { 0.0 };
            let (x, y) = a.scene.pixel_of(i, z, W, H);
            assert_eq!(a.scene.square_at(x, y, W, H), Some(i), "square {i} seen from {}", if white { "White" } else { "Black" });
        }
        assert_eq!(a.scene.square_at(2.0, 2.0, W, H), None, "the table is not a square");
    }
}

#[test]
fn two_moves_by_clicking_squares_on_the_3d_board() {
    hermetic_home();
    let mut a = app3d();
    click(&mut a, "e2", 0.3);
    assert_eq!(a.selected, Some(sq("e2")));
    click(&mut a, "e4", 0.0);
    assert_eq!(a.game.history.len(), 1);
    assert_eq!(a.game.history[0].san, "e4");
    let (board, last) = (scene_board(&a), a.game.history.last().map(|h| (h.m.frm as usize, h.m.to as usize)));
    a.scene.set_position(board, last, true);
    assert_eq!(a.scene.flight_from_to(), Some((sq("e2"), sq("e4"))), "the piece flies");
    a.scene.skip_anim();
    click(&mut a, "e7", 0.3);
    click(&mut a, "e5", 0.0);
    assert_eq!(a.game.history.len(), 2);
    assert_eq!(a.game.history[1].san, "e5");
}

#[test]
fn a_carried_piece_is_dropped_on_its_square_without_a_flight() {
    hermetic_home();
    let mut a = app3d();
    let (x0, y0) = a.scene.pixel_of(sq("g1"), 0.3, W, H);
    a.pointer3d(0, 0, x0, y0, W, H);
    assert_eq!(a.selected, Some(sq("g1")));
    let (x1, y1) = a.scene.pixel_of(sq("f3"), 0.35, W, H);
    for k in 1..=5 {
        let f = k as f32 / 5.0;
        a.pointer3d(2, 2, x0 + (x1 - x0) * f, y0 + (y1 - y0) * f, W, H);
    }
    a.pointer3d(1, 0, x1, y1, W, H);
    assert_eq!(a.game.history.len(), 1);
    assert_eq!(a.game.history[0].san, "Nf3");
    let board = scene_board(&a);
    a.scene.set_position(board, Some((sq("g1"), sq("f3"))), true);
    assert_eq!(a.scene.flight_from_to(), None, "a dropped piece is not flown again");
}

#[test]
fn right_drag_turns_the_board_and_wheel_zooms() {
    hermetic_home();
    let mut a = app3d();
    a.pointer3d(0, 1, 400.0, 400.0, W, H);
    a.pointer3d(2, 2, 480.0, 380.0, W, H);
    assert!(a.scene.yaw > 15.0 && a.scene.tilt > 2.0, "{} {}", a.scene.yaw, a.scene.tilt);
    a.pointer3d(1, 1, 480.0, 380.0, W, H);
    a.scene.wheel(1.0);
    assert!(a.scene.zoom < 1.0);
    a.scene.reset_view();
    assert_eq!((a.scene.zoom, a.scene.yaw, a.scene.tilt), (1.0, 0.0, 0.0));
}

#[test]
fn the_picture_shows_board_and_pieces() {
    hermetic_home();
    let a = app3d();
    let s: &Scene = &a.scene;
    let t = std::time::Instant::now();
    let px = s.render(430, 450, 1);
    eprintln!("3d frame 430x450 ss1: {:?}", t.elapsed());
    assert_eq!(px.len(), 430 * 450 * 4);
    let at = |x: usize, y: usize| &px[(y * 430 + x) * 4..(y * 430 + x) * 4 + 3];
    let corner = at(3, 3);
    assert!(corner[2] > corner[0], "slate table at the corner: {corner:?}");
    let centre = at(215, 225);
    assert!(centre[0] > centre[2], "warm wood at the centre: {centre:?}");
    assert_eq!(px, s.render(430, 450, 1));
}

fn en_passant_scene() -> Scene {
    let mut s = Scene::new();
    let mut old = [0u8; 64];
    old[sq("e5")] = 1;
    old[sq("d5")] = 7;
    let mut new = [0u8; 64];
    new[sq("d6")] = 1;
    s.set_position(old, None, true);
    s.set_position(new, Some((sq("e5"), sq("d6"))), true);
    s
}

fn patch_diff(a: &[u8], b: &[u8], w: usize, cx: usize, cy: usize, r: usize) -> f64 {
    let mut sum = 0.0;
    let mut n = 0.0;
    for y in cy - r..cy + r {
        for x in cx - r..cx + r {
            for k in 0..3 {
                sum += (a[(y * w + x) * 4 + k] as f64 - b[(y * w + x) * 4 + k] as f64).abs();
                n += 1.0;
            }
        }
    }
    sum / n
}

#[test]
fn a_captured_piece_fades_out_after_the_capturing_piece_lands() {
    hermetic_home();
    let (w, h) = (430usize, 450usize);
    let mut s = en_passant_scene();
    let (cx, cy) = s.pixel_of(sq("d5"), 0.3, w as f32, h as f32);
    let (cx, cy) = (cx as usize, cy as usize);
    let mut done = en_passant_scene();
    done.skip_anim();
    let settled = done.render(w as u32, h as u32, 1);
    let mut diffs = vec![];
    for t in [0.5f32, 0.86, 0.93, 0.99] {
        s.hold_flight(t);
        let px = s.render(w as u32, h as u32, 1);
        diffs.push(patch_diff(&px, &settled, w, cx, cy, 14));
    }
    eprintln!("patch differences from the settled board at t = 0.5, 0.86, 0.93, 0.99: {diffs:?}");
    assert!(diffs[0] > 3.0, "the pawn is there before the fade: {diffs:?}");
    assert!(diffs[1] > diffs[2] && diffs[2] > diffs[3], "it fades gradually, not all at once: {diffs:?}");
    assert!(diffs[3] < diffs[1] * 0.4, "and is nearly gone at the end: {diffs:?}");
    s.hold_flight(0.93);
    assert_eq!(s.render(w as u32, h as u32, 1), s.render(w as u32, h as u32, 1));
}

#[test]
fn the_mentor_lights_squares_and_draws_arrows_on_both_boards() {
    hermetic_home();
    use kramnik::cmbook::Comment;
    let mut a = app3d();
    let mut map = std::collections::HashMap::new();
    map.insert("e4".to_string(), Comment { eco: "B00".into(), name: "King's Pawn".into(), text: "x".into(), squares: vec![sq("d4"), sq("f4")], arrows: vec![(sq("g1"), sq("f3"))] });
    a.mentor.set(map);
    assert!(a.play_token("e2e4"));
    assert!(!a.aids.mentor_board);
    assert!(!a.decor().arrows.iter().any(|ar| ar.from == sq("g1") && ar.to == sq("f3")));
    a.aids.mentor_board = true;
    let d = a.decor();
    assert_eq!(d.zones.get(&sq("d4")), Some(&kramnik_ui::aids::MENTOR_ZONE));
    assert_eq!(d.zones.get(&sq("f4")), Some(&kramnik_ui::aids::MENTOR_ZONE));
    assert!(d.arrows.iter().any(|ar| ar.from == sq("g1") && ar.to == sq("f3")));
    assert!(a.play_token("e7e5"));
    assert!(a.decor().zones.get(&sq("d4")).is_none(), "no comment on the next position: nothing marked");
}

#[test]
fn turning_draws_at_full_size() {
    hermetic_home();
    let mut s = Scene::new();
    s.on = true;
    let mut b = [0u8; 64];
    b[sq("e1")] = 6;
    b[sq("e8")] = 12;
    s.set_position(b, None, true);
    let (w, h) = (1600.0f32, 960.0f32);
    let still = s.draw_size(w, h);
    s.right_press(400.0, 400.0);
    assert!(s.orbiting());
    s.mouse_move(480.0, 380.0, w, h, false, true);
    assert!(s.orbiting() && s.busy());
    assert_eq!(s.draw_size(w, h), still);
    assert_eq!(still, (1500, 900));
    let px = s.render(still.0, still.1, 1);
    assert_eq!(px.len(), 1500 * 900 * 4);
    let at = |x: usize, y: usize| px[(y * 1500 + x) * 4];
    let busy_rows = (300..600).filter(|&y| (0..1500 - 1).step_by(3).any(|x| at(x, y) != at(x + 1, y))).count();
    assert!(busy_rows > 250, "{busy_rows}");
    let mut st = Scene::new();
    st.on = true;
    st.set_position(b, None, true);
    st.yaw = s.yaw;
    st.tilt = s.tilt;
    let fast = st.render(430, 450, 1);
    assert_eq!(fast, st.render(430, 450, 1));
    let exact = st.render(430, 450, 2);
    let d: f64 = fast.chunks(4).zip(exact.chunks(4)).map(|(p, q)| (0..3).map(|k| (p[k] as f64 - q[k] as f64).abs()).sum::<f64>() / 3.0).sum::<f64>() / (430.0 * 450.0);
    eprintln!("mean difference moving v still frame: {d:.2}");
    assert!(d < 6.0, "{d}");
}

fn hermetic_home() {
    static HOME: std::sync::Once = std::sync::Once::new();
    HOME.call_once(|| unsafe {
        iq_common::test_support::scratch_home(module_path!());
    });
}
