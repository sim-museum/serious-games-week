// SPDX-License-Identifier: MPL-2.0

use vu_gd::*;
use vu_sim::key_throw::*;

const KEYS: [i64; 20] = [
    keys::KP_0, keys::KP_1, keys::KP_2, keys::KP_3, keys::KP_4, keys::KP_5, keys::KP_6, keys::KP_7, keys::KP_8, keys::KP_9,
    keys::KP_ADD, keys::KP_SUBTRACT, keys::KP_PERIOD, keys::KP_ENTER, keys::LEFT, keys::RIGHT, keys::UP, keys::DOWN, 65, 32,
];

fn fs(x: f64) -> String {
    if x.fract() == 0.0 { format!("{x:.1}") } else { format!("{x}") }
}

fn state_line(k: &KeyThrow, ret: &str) -> String {
    let g = k.apply();
    format!(
        "{ret} arrow={} lb={} rb={} x={} y={} fake={} lt={} rt={} last={} note={} what={} any={} ltf={} rtf={} pad={},{},{},{},{},{}",
        k.arrow, k.lb, k.rb, k.x, k.y, k.fake, k.lt_level, k.rt_level, k.last_trigger, k.note, k.what(), k.any(), fs(k.lt()),
        fs(k.rt()), g.lb_down, g.rb_down, g.x_down, g.y_down, fs(g.lt), fs(g.rt)
    )
}

#[test]
fn key_throw_matches_godot() {
    let text = std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/../../tools/godot/corpus/key_throw_corpus.txt")).unwrap();
    let mut lines = text.lines();
    let mut consts: Vec<String> = Vec::new();
    for key in KEYS {
        consts.push(format!(
            "{}:{}:{}:{}",
            key,
            arrow_button(key).unwrap_or(-1),
            button_of(key).unwrap_or(-1),
            name_of(key).unwrap_or("")
        ));
    }
    assert_eq!(lines.next().unwrap(), format!("keys {}", consts.join(" ")));
    let j = [joy::A, joy::B, joy::X, joy::Y, joy::LEFT_STICK, joy::LEFT_SHOULDER, joy::RIGHT_SHOULDER, joy::DPAD_UP, joy::DPAD_DOWN, joy::DPAD_LEFT, joy::DPAD_RIGHT];
    let js: Vec<String> = j.iter().map(|x| x.to_string()).collect();
    assert_eq!(lines.next().unwrap(), format!("joy [{}]", js.join(", ")));
    let lv: Vec<String> = LEVELS.iter().map(|x| fs(*x)).collect();
    assert_eq!(
        lines.next().unwrap(),
        format!(
            "levels [{}] thrown {{ 14: \"{}\", 13: \"{}\", 11: \"{}\", 12: \"{}\" }}",
            lv.join(", "),
            dpad_throw(joy::DPAD_RIGHT),
            dpad_throw(joy::DPAD_LEFT),
            dpad_throw(joy::DPAD_UP),
            dpad_throw(joy::DPAD_DOWN)
        )
    );
    let mut r = GdRng::with_seed(99);
    for c in 0..60 {
        let mut k = KeyThrow::new();
        assert_eq!(lines.next().unwrap(), format!("seq {c} {}", state_line(&k, "-")));
        for s in 0..40 {
            let key = KEYS[r.randi_range(0, KEYS.len() as i64 - 1) as usize];
            let mut ret = "-".to_string();
            if r.randi_range(0, 3) == 0 {
                k.arrow = if is_arrow(key) { key } else { 0 };
            } else {
                ret = k.option(key).to_string();
            }
            assert_eq!(lines.next().unwrap(), format!("{c}.{s} {key} {}", state_line(&k, &ret)), "seq {c} step {s}");
        }
    }
    assert!(lines.next().is_none());
}
