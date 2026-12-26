// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use biq_ui::{headless, pad, paths, Ctl, MainWindow};
use i_slint_backend_testing::ElementQuery;
use iq_pad::hints::terms;
use iq_pad::InputKind;
use iq_sgwplay::pads::SharedPads;
use slint::platform::WindowEvent;
use slint::{ComponentHandle, Model};
use std::path::PathBuf;

fn drawn_texts(win: &MainWindow) -> String {
    ElementQuery::from_root(win)
        .match_descendants()
        .match_accessible_role(i_slint_backend_testing::AccessibleRole::Text)
        .find_all()
        .into_iter()
        .filter(|e| e.size().width > 0.0 && e.size().height > 0.0)
        .filter_map(|e| e.accessible_label().map(|s| s.to_string()))
        .filter(|s| !s.trim().is_empty())
        .collect::<Vec<_>>()
        .join("\n")
}

fn key_bar(win: &MainWindow) -> String {
    win.get_pad_keys().iter().chain(win.get_pad_keys2().iter()).map(|k| format!("{}  {}", k.key, k.text)).collect::<Vec<_>>().join("    ")
}

fn main() {
    biq_ui::testenv::isolate();
    let out = std::env::var("HINTS_SHOT_DIR").map(PathBuf::from).unwrap_or_else(|_| std::env::temp_dir().join("biq_hints_kind"));
    std::fs::create_dir_all(&out).unwrap();
    let tmp = std::env::temp_dir().join(format!("biq_hints_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&tmp);
    std::fs::create_dir_all(&tmp).unwrap();
    unsafe {
        std::env::set_var("BIQ_TRICK_PAUSE_MS", "0");
        std::env::set_var("BIQ_LOG_DIR", tmp.join("log"));
        std::env::set_var("IQ_LLM_KEEP_WARM", "0");
        std::env::set_var("IQ_LLM_BASE_URL", biq_ui::fake_llm::DEAD_URL);
    }
    let size = (1600u32, 1000u32);
    let adapter = headless::install(size.0, size.1);
    let win = MainWindow::new().expect("window");
    win.show().expect("show");
    let pads = SharedPads::new();
    pads.plug("p1", "Pad one");
    pad::set_source(Box::new(pads.clone()));
    let ctl = Ctl::new(&win, paths::find_env(), 3);
    ctl.set_seating(biq_core::models::SOUTH, true);
    ctl.pad_attach("p1");
    ctl.start();
    ctl.show();
    let fails = std::cell::RefCell::new(Vec::<String>::new());
    let check = |kind: InputKind, what: &str, text: &str| {
        let w = terms::wrong_for(kind, text);
        let ok = w.is_empty();
        println!("{} {kind:?} {what}: {}", if ok { "ok  " } else { "FAIL" }, if ok { String::new() } else { format!("{w:?} in {text}") });
        if !ok {
            fails.borrow_mut().push(format!("{kind:?} {what}: {w:?}"));
        }
    };
    let bar = key_bar(&win);
    if bar.is_empty() {
        fails.borrow_mut().push("the pad's key bar shows".into());
    }
    check(InputKind::Pad, "the key bar", &bar);
    check(InputKind::Pad, "the window", &drawn_texts(&win));
    let _ = headless::render_png(&adapter, size.0, size.1, &out.join("bridge_table_pad.png"));
    let k: slint::SharedString = "h".into();
    win.window().dispatch_event(WindowEvent::KeyPressed { text: k.clone() });
    win.window().dispatch_event(WindowEvent::KeyReleased { text: k });
    ctl.show();
    if !key_bar(&win).is_empty() {
        fails.borrow_mut().push(format!("after a key the key bar goes: {}", key_bar(&win)));
    }
    check(InputKind::KeyboardMouse, "the window", &drawn_texts(&win));
    let _ = headless::render_png(&adapter, size.0, size.1, &out.join("bridge_table_keyboard.png"));
    let fails = fails.into_inner();
    if fails.is_empty() {
        println!("hints_kind: all checks passed");
        biq_core::game::exit_clean(0);
    }
    println!("hints_kind: {} FAILED: {fails:?}", fails.len());
    biq_core::game::exit_clean(1);
}
