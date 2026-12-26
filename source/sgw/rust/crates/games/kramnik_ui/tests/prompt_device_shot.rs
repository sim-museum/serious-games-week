// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use std::time::Instant;

use iq_sgwplay::pads::SharedPads;
use iq_sgwplay::seats::Plan;
use kramnik_ui::{padnav, refresh, shot};
use slint::ComponentHandle;

const W: u32 = 1280;
const H: u32 = 800;

fn plan(device: &str) -> Plan {
    let json = format!(
        r#"{{"game":"kramnikchess","mode":"local","seats":[{{"index":0,"kind":"here","device":"{device}","screen":0,"name":"Ann"}},{{"index":1,"kind":"ai","device":"","screen":0,"name":""}}],"address":"","port":47810,"password":"","name":"","extra":[]}}"#
    );
    Plan::from_json(&json).unwrap()
}

#[test]
#[ignore]
fn scene() {
    let Ok(scene) = std::env::var("HINT_SCENE") else { return };
    let out = std::env::var("HINT_OUT").unwrap_or_else(|_| std::env::temp_dir().to_string_lossy().into_owned());
    let h = std::env::temp_dir().join(format!("kramnik_hint_home_{}", std::process::id()));
    std::fs::create_dir_all(&h).unwrap();
    unsafe { iq_common::test_support::isolate_home(&h) };
    let sw = shot::install(W, H);
    let (win, st) = kramnik_ui::build();
    win.window().set_size(slint::PhysicalSize::new(W, H));
    win.show().unwrap();
    let pads = SharedPads::new();
    if scene != "auto-nopad-card" {
        pads.plug("p1", "Xbox Wireless Controller");
    }
    {
        let mut a = st.borrow_mut();
        a.set_data_dir(&h.join("data"));
        a.pad_source = Box::new(pads.clone());
        a.pump_pads(Instant::now());
    }
    let press = |name: &str| {
        pads.press("p1", name);
        st.borrow_mut().pump_pads(Instant::now());
        padnav::run(&win, &st);
        refresh(&win, &st);
    };
    match scene.as_str() {
        "kb-card" | "kb-press" => st.borrow_mut().apply_plan(&plan("keyboard")),
        "pad-card" | "pad-press" => st.borrow_mut().apply_plan(&plan("p1")),
        _ => {}
    }
    refresh(&win, &st);
    match scene.as_str() {
        "kb-press" | "pad-press" => {
            press("right");
            press("up");
        }
        "solo-lobby-kb" => {
            let mut a = st.borrow_mut();
            a.open_lobby(Some("local"));
            let l = a.lobby.take().map(|l| l.into_solo());
            a.lobby = l;
        }
        _ => st.borrow_mut().card_open = true,
    }
    refresh(&win, &st);
    let a = st.borrow();
    println!("scene {scene}: pad key {:?}", a.pad_key_text());
    println!("scene {scene}: rings {}", a.pad_rings.len());
    if a.card_open {
        println!("scene {scene}: card\n{}", a.card_text());
    }
    if let Some(v) = a.lobby_view() {
        println!("scene {scene}: lobby hint {:?}", v.hint);
    }
    drop(a);
    std::fs::create_dir_all(&out).unwrap();
    let path = format!("{out}/{scene}.png");
    shot::render_png(&sw, W, H, &path).unwrap();
    println!("wrote {path}");
    st.borrow_mut().close_down();
}
