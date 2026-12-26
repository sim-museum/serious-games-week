// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
pub mod aids;
pub mod analog;
pub mod cardtext;
pub mod chat;
pub mod analog_ui;
pub mod demo;
pub mod dialogpad;
pub mod filebrowser;
pub mod help;
pub mod monitor;
pub mod pad;
pub mod pointpad;
pub mod pointscan;
pub mod scroll;
pub mod padnav;
pub mod textzoom;
pub mod winmode;

use iq_common::palette::Palette;
use iq_common::zoom::{Key, KeyInput};
use slint::platform::Key as SKey;
use slint::{Model, ModelRc, SharedString, VecModel};

slint::include_modules!();

pub fn app_id() {
    let _ = slint::set_xdg_app_id(iq_common::about::APP_ID);
}

pub fn slint_dir() -> &'static str {
    concat!(env!("CARGO_MANIFEST_DIR"), "/ui")
}

#[derive(Clone, Copy, Debug)]
pub struct KeyOptions {
    pub digits_are_keypad: bool,
    pub nav_keys_are_keypad: bool,
}

impl Default for KeyOptions {
    fn default() -> Self {
        KeyOptions { digits_are_keypad: true, nav_keys_are_keypad: false }
    }
}

pub fn key_input(
    text: &str,
    ctrl: bool,
    alt: bool,
    shift: bool,
    meta: bool,
    repeat: bool,
    opts: KeyOptions,
) -> KeyInput {
    let mut it = text.chars();
    let (c, rest) = (it.next(), it.next());
    let is = |k: SKey| c == Some(char::from(k)) && rest.is_none();
    let (key, keypad) = if let (Some(d @ '0'..='9'), None) = (c, rest) {
        (Key::Digit(d as u8 - b'0'), opts.digits_are_keypad)
    } else if is(SKey::Escape) {
        (Key::Escape, false)
    } else if is(SKey::Return) {
        (Key::Enter, true)
    } else {
        let nav = |k| (k, opts.nav_keys_are_keypad);
        if is(SKey::Home) {
            nav(Key::Home)
        } else if is(SKey::UpArrow) {
            nav(Key::Up)
        } else if is(SKey::PageUp) {
            nav(Key::PageUp)
        } else if is(SKey::LeftArrow) {
            nav(Key::Left)
        } else if is(SKey::RightArrow) {
            nav(Key::Right)
        } else if is(SKey::End) {
            nav(Key::End)
        } else if is(SKey::DownArrow) {
            nav(Key::Down)
        } else if is(SKey::PageDown) {
            nav(Key::PageDown)
        } else if is(SKey::Insert) {
            nav(Key::Insert)
        } else if let Some(n) = [
            SKey::F1,
            SKey::F2,
            SKey::F3,
            SKey::F4,
            SKey::F5,
            SKey::F6,
            SKey::F7,
            SKey::F8,
            SKey::F9,
            SKey::F10,
            SKey::F11,
            SKey::F12,
        ]
        .iter()
        .position(|&k| is(k))
        {
            (Key::F(n as u8 + 1), false)
        } else {
            (Key::Other, false)
        }
    };
    KeyInput { key, keypad, ctrl, alt, meta, shift, auto_repeat: repeat }
}

pub fn update_rows<R: Clone + PartialEq + 'static>(current: ModelRc<R>, new: Vec<R>) -> ModelRc<R> {
    if let Some(vm) = current.as_any().downcast_ref::<VecModel<R>>() {
        if vm.row_count() == new.len() {
            for (i, r) in new.into_iter().enumerate() {
                if vm.row_data(i).as_ref() != Some(&r) {
                    vm.set_row_data(i, r);
                }
            }
            return current;
        }
    }
    ModelRc::new(VecModel::from(new))
}

pub fn palette_rows<R: Clone + 'static>(
    p: &Palette,
    make: impl Fn(SharedString, SharedString, SharedString, bool) -> R,
) -> ModelRc<R> {
    let rows: Vec<R> = p
        .rows()
        .iter()
        .map(|c| make(c.label().into(), c.where_.as_str().into(), c.key.as_str().into(), c.enabled))
        .collect();
    ModelRc::new(VecModel::from(rows))
}

pub fn palette_selected(p: &Palette) -> i32 {
    p.selected().map_or(-1, |s| s as i32)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn digits_and_special_keys() {
        let o = KeyOptions::default();
        let k = key_input("4", false, false, false, false, false, o);
        assert_eq!((k.key, k.keypad), (Key::Digit(4), true));
        let k = key_input(&String::from(char::from(SKey::Escape)), false, false, false, false, false, o);
        assert_eq!(k.key, Key::Escape);
        let k = key_input(&String::from(char::from(SKey::F7)), false, false, false, false, true, o);
        assert_eq!((k.key, k.auto_repeat), (Key::F(7), true));
        let k = key_input(&String::from(char::from(SKey::LeftArrow)), false, false, false, false, false, o);
        assert!(!k.keypad && k.key == Key::Left);
        let o2 = KeyOptions { nav_keys_are_keypad: true, ..o };
        let k = key_input(&String::from(char::from(SKey::LeftArrow)), false, false, false, false, false, o2);
        assert!(k.keypad);
        assert_eq!(key_input("a", false, false, false, false, false, o).key, Key::Other);
        assert_eq!(key_input("44", false, false, false, false, false, o).key, Key::Other);
    }
}

pub fn lobby_setup_act(m: &mut iq_sgwplay::lobby::LobbyModel, act: &str, row: i32, value: i32, text: &str) -> bool {
    let r = row.max(0) as usize;
    match act {
        "name" => m.set_row_name(r, text),
        "colour" => m.set_row_colour(r, value.max(0) as usize),
        "device" => m.step_row_device(r, value as i64),
        "screen" => m.step_row_screen(r, value as i64),
        "net" => m.step_net(value as i64),
        "remove" => m.remove_row(r),
        "add-here" => m.add_here(),
        "add-net" => m.add_net(),
        "undo" => m.undo_add(),
        "back" => m.back(),
        "host" | "join" => m.choose(act),
        "watch" => m.toggle_watch_only(),
        _ => return false,
    }
    true
}

#[macro_export]
macro_rules! lobby_setup_data {
    ($setup:expr, $current_rows:expr, $Data:ident, $Row:ident) => {{
        let s: &iq_sgwplay::lobby::SetupView = $setup;
        let rows: Vec<$Row> = s
            .rows
            .iter()
            .map(|r| $Row {
                kind: r.kind,
                label: r.label.as_str().into(),
                name: r.name.as_str().into(),
                nstate: r.nstate,
                device: r.device.as_str().into(),
                screen: r.screen.as_str().into(),
                count: r.count.as_str().into(),
                colours: slint::ModelRc::new(slint::VecModel::from(iq_sgwplay::lobby::pcolour_ints(&r.pcolours))),
                focus: r.focus,
                remove_focus: r.remove_focus,
                typing: r.typing.as_str().into(),
                removable: r.removable,
            })
            .collect();
        $Data {
            on: s.on,
            rows: $crate::update_rows($current_rows, rows),
            add_here: s.add_here.as_str().into(),
            add_net: s.add_net.as_str().into(),
            add_focus: s.add_focus,
            note: s.note.as_str().into(),
            add_here_hint: s.add_here_hint.as_str().into(),
            undo: s.undo.as_str().into(),
            back: s.back,
            summary: s.summary.as_str().into(),
            watch: s.watch.as_str().into(),
            watch_on: s.watch_on,
            choose: s.choose,
            choose_focus: s.choose_focus,
            host_words: s.host_words.as_str().into(),
            join_words: s.join_words.as_str().into(),
        }
    }};
}
