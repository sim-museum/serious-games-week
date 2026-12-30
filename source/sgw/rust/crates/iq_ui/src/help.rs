// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
pub use iq_help;
use iq_help::HelpKey;
use slint::platform::Key;

pub fn key_of(text: &str, shift: bool) -> Option<HelpKey> {
    let is = |k: Key| text == String::from(char::from(k));
    Some(if is(Key::UpArrow) {
        HelpKey::Up
    } else if is(Key::DownArrow) {
        HelpKey::Down
    } else if is(Key::LeftArrow) {
        HelpKey::Left
    } else if is(Key::RightArrow) {
        HelpKey::Right
    } else if text == "\n" || text == "\r" {
        HelpKey::Enter
    } else if text == "\u{8}" || text == "\u{7f}" {
        HelpKey::Back
    } else if text == "\u{1b}" {
        HelpKey::Esc
    } else if is(Key::F1) {
        HelpKey::Help
    } else if text == "\u{19}" || (text == "\t" && shift) {
        HelpKey::BackTab
    } else if text == "\t" {
        HelpKey::Tab
    } else if is(Key::PageUp) {
        HelpKey::PageUp
    } else if is(Key::PageDown) {
        HelpKey::PageDown
    } else if is(Key::Home) {
        HelpKey::Home
    } else if is(Key::End) {
        HelpKey::End
    } else {
        let mut cs = text.chars();
        match (cs.next(), cs.next()) {
            (Some(c), None) if !c.is_control() && (c as u32) < 0xf700 => HelpKey::Char(c),
            _ => return None,
        }
    })
}

pub fn click_of(kind: &str, i: i32) -> Option<iq_help::Click> {
    use iq_help::Click;
    let n = i.max(0) as usize;
    let i_signed = i;
    let i = n;
    Some(match kind {
        "page" => Click::Page(i),
        "device" => Click::Device(i),
        "row" => Click::Row(i),
        "reader" => Click::Reader,
        "more" => Click::ContextTopic,
        "close" => Click::Close,
        "scroll" => Click::Scroll(i_signed),
        _ => return None,
    })
}

pub fn lit_code(l: iq_help::Lit) -> i32 {
    match l {
        iq_help::Lit::Body => 0,
        iq_help::Lit::Off => 1,
        iq_help::Lit::Live => 2,
        iq_help::Lit::Modifier => 3,
    }
}

#[macro_export]
macro_rules! help_bridge {
    ($win:ty) => {
        #[allow(dead_code)]
        pub fn help_push(win: &$win, v: &$crate::help::iq_help::View) {
            use slint::{ComponentHandle, ModelRc, SharedString, VecModel};
            let g = win.global::<HelpData>();
            g.set_title(v.title.as_str().into());
            g.set_page(v.page as i32);
            g.set_ctx_title(v.ctx_title.as_str().into());
            g.set_ctx_text(v.ctx_text.as_str().into());
            g.set_ctx_more(v.ctx_more.as_str().into());
            let devs: Vec<SharedString> = v.devices.iter().map(|d| SharedString::from(d.name())).collect();
            g.set_devices(ModelRc::new(VecModel::from(devs)));
            g.set_device(v.device as i32);
            let m = &v.map;
            g.set_map_w(m.w);
            g.set_map_h(m.h);
            g.set_map_callouts(!m.callouts.is_empty() || m.device != $crate::help::iq_help::Device::Keyboard);
            let parts: Vec<HelpPart> = m
                .parts
                .iter()
                .map(|p| HelpPart { x: p.x, y: p.y, w: p.w, h: p.h, r: p.r, hole: p.hole, label: p.label.as_str().into(), lit: $crate::help::lit_code(p.lit), tag: p.tag as i32 })
                .collect();
            g.set_parts(ModelRc::new(VecModel::from(parts)));
            let calls: Vec<HelpCallout> = m
                .callouts
                .iter()
                .map(|c| HelpCallout { x1: c.from.0, y1: c.from.1, x2: c.to.0, y2: c.to.1, right: c.right, text: c.text.as_str().into(), lines: c.text.lines().count() as i32 })
                .collect();
            g.set_callouts(ModelRc::new(VecModel::from(calls)));
            let legend: Vec<HelpLegendRow> = if m.device == $crate::help::iq_help::Device::Keyboard {
                m.legend.iter().map(|r| HelpLegendRow { keys: r.keys.as_str().into(), action: r.action.as_str().into(), head: r.head, col: r.col as i32, row: r.row as i32 }).collect()
            } else {
                Vec::new()
            };
            g.set_legend_rows(if legend.is_empty() { 0 } else { m.legend_rows as i32 });
            g.set_legend(ModelRc::new(VecModel::from(legend)));
            g.set_legend_cols(m.legend_cols as i32);
            g.set_map_note(m.note.as_str().into());
            let rows: Vec<HelpTreeRow> = v.rows.iter().map(|r| HelpTreeRow { depth: r.depth as i32, title: r.title.as_str().into(), kids: r.kids, open: r.open }).collect();
            g.set_rows(ModelRc::new(VecModel::from(rows)));
            g.set_cursor(v.cursor as i32);
            g.set_reading(v.reading);
            g.set_topic_title(v.topic_title.as_str().into());
            g.set_topic_path(v.topic_path.as_str().into());
            g.set_topic_text(v.topic_text.as_str().into());
            g.set_scroll(v.scroll as i32);
            g.set_search(v.search.as_str().into());
            g.set_searching(v.searching);
            g.set_hint(v.hint.as_str().into());
            g.set_close_text(v.close.as_str().into());
        }

        #[allow(dead_code)]
        pub fn help_clicks(win: &$win, f: impl Fn($crate::help::iq_help::Click) + 'static) {
            use slint::ComponentHandle;
            win.global::<HelpData>().on_clicked(move |kind, i| {
                if let Some(c) = $crate::help::click_of(kind.as_str(), i) {
                    f(c);
                }
            });
        }
    };
}

pub fn pad_id(b: iq_pad::dev::Button) -> &'static str {
    use iq_pad::dev::Button as B;
    match b {
        B::A => "A",
        B::B => "B",
        B::X => "X",
        B::Y => "Y",
        B::Lb => "LB",
        B::Rb => "RB",
        B::Lt => "LT",
        B::Rt => "RT",
        B::Back | B::Guide => "Back",
        B::Start => "Start",
        B::Ls => "L3",
        B::Rs => "R3",
        B::Up => "DpadUp",
        B::Down => "DpadDown",
        B::Left => "DpadLeft",
        B::Right => "DpadRight",
    }
}

use iq_help::Binding;

pub fn suite_keys(chat: bool) -> Vec<Binding> {
    let g = "In every game";
    let mut v = vec![
        Binding::key("F1", "help (this page)").group(g),
        Binding::key("Esc", "game menu (a dialog closes first)").group(g),
        Binding::key("Tab", "hold: who is playing").group(g),
        Binding::key("Ctrl+K", "search every command").group(g),
        Binding::keys(&["Num1", "Num2", "Num3", "Num4", "Num5", "Num6", "Num7", "Num8", "Num9"], "zoom that part of the window").shown("Numpad 1-9").group(g),
        Binding::key("F11", "full screen and back").group(g),
        Binding::keys(&["Ctrl+=", "Ctrl+-", "Ctrl+0"], "text larger / smaller / normal").shown("Ctrl + / - / 0").group(g),
    ];
    if chat {
        v.push(Binding::key("Enter", "chat with the other players").group(g));
    }
    v
}

pub fn suite_pad(b: &iq_pad::buttons::Buttons, screens: bool) -> Vec<Binding> {
    let mut v = vec![
        Binding::pad(pad_id(b.menu), "game menu"),
        Binding::pad(pad_id(b.card), "help (this page)"),
        Binding::new(iq_help::Device::Pad, &[&format!("{}+{}", pad_id(b.who.0), pad_id(b.who.1))], "together: who is playing"),
        Binding::pad(pad_id(b.open), "pick mode: a 3x3 grid on your screen (D-pad: square, A: its points, A: press it, B: back)"),
        Binding::pad(pad_id(b.sub), "while picking: a finer grid inside the square"),
    ];
    if screens {
        v.push(Binding::pad(pad_id(b.screens), "the next screen"));
    }
    v
}

pub fn dialog_bindings(b: &iq_pad::buttons::Buttons) -> Vec<Binding> {
    let g = "In a dialog";
    vec![
        Binding::keys(&["Tab", "Shift+Tab"], "next / previous field or button").group(g),
        Binding::keys(&["Up", "Down"], "change a choice or move in a list").group(g),
        Binding::key("Space", "tick a box or press the button in focus").group(g),
        Binding::key("Enter", "OK").group(g),
        Binding::key("Esc", "cancel and close").group(g),
        Binding::key("F1", "help (this page)").group(g),
        Binding::mouse("Left", "use a field, a tick box or a button"),
        Binding::mouse("Wheel", "scroll a list"),
        Binding::pad("Dpad", "choose a field or button"),
        Binding::pad(pad_id(b.use_), "use it"),
        Binding::pad(pad_id(b.back), "close"),
        Binding::pad(pad_id(b.menu), "OK"),
        Binding::new(iq_help::Device::Pad, &[pad_id(b.prev), pad_id(b.next)], "previous / next control"),
        Binding::pad(pad_id(b.card), "help (this page)"),
    ]
}

pub fn menu_bindings(b: &iq_pad::buttons::Buttons) -> Vec<Binding> {
    let g = "In the menu";
    vec![
        Binding::keys(&["Up", "Down"], "choose an entry").group(g),
        Binding::key("Enter", "use it").group(g),
        Binding::key("Esc", "close the menu").group(g),
        Binding::key("F1", "help (this page)").group(g),
        Binding::mouse("Left", "use an entry"),
        Binding::pad("Dpad", "choose an entry"),
        Binding::pad(pad_id(b.use_), "use it"),
        Binding::pad(pad_id(b.back), "close the menu"),
        Binding::pad(pad_id(b.card), "help (this page)"),
    ]
}

pub fn help_takes(text: &str, ctrl: bool) -> bool {
    !(text == String::from(char::from(Key::F11)) || (ctrl && matches!(text, "+" | "=" | "-" | "0")))
}
