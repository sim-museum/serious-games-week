// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use std::rc::Rc;

use slint::platform::software_renderer::{MinimalSoftwareWindow, RepaintBufferType};
use slint::platform::{Platform, WindowAdapter};
use slint::{ComponentHandle, Model, PhysicalSize};

struct P(Rc<MinimalSoftwareWindow>);
impl Platform for P {
    fn create_window_adapter(&self) -> Result<Rc<dyn WindowAdapter>, slint::PlatformError> {
        Ok(self.0.clone())
    }
}

#[test]
fn pictures_of_show_tells_and_of_the_watching_view() {
    let home = std::path::PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("pui_tellshots_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&home);
    unsafe {
        iq_common::test_support::isolate_home(&home);
        std::env::set_var("XDG_CONFIG_HOME", &home);
        std::env::set_var("SGW_OFF", "1");
        std::env::set_var("SGW_LLM", "none");
        std::env::set_var("IQ_LLM_KEEP_WARM", "0");
    }
    let (w, h) = (1600u32, 1000u32);
    let sw = MinimalSoftwareWindow::new(RepaintBufferType::NewBuffer);
    slint::platform::set_platform(Box::new(P(sw.clone()))).unwrap();
    sw.set_size(PhysicalSize::new(w, h));
    let (win, st) = poker_ui::build_seeded(20261217);
    win.window().set_size(PhysicalSize::new(w, h));
    win.show().unwrap();
    st.borrow_mut().think_ms = 0;
    let dir = std::env::var("POKER_TELLS_SHOT_DIR").map(std::path::PathBuf::from).unwrap_or_else(|_| std::env::temp_dir().join("poker_tells_shots"));
    let tag = std::env::var("POKER_TELLS_SHOT_TAG").unwrap_or_else(|_| "now".into());
    std::fs::create_dir_all(&dir).unwrap();
    let shot = |name: &str| {
        let p = dir.join(format!("tells_{tag}_{name}.png"));
        poker_ui::shot::render_png(&sw, w, h, &p.to_string_lossy()).unwrap();
        let rows = win.get_stat_rows();
        let text: Vec<String> = (0..rows.row_count()).filter_map(|i| rows.row_data(i)).map(|r| format!("{} | tell {:?} | bar {:?} think {} truth {} cg {} nums {:?}", r.name, r.tell, r.bar, r.think, r.truth, r.cg, r.nums)).collect();
        std::fs::write(p.with_extension("txt"), text.join("\n")).unwrap();
    };
    let mut flop = false;
    let mut folded = false;
    for _hand in 0..40 {
        if st.borrow().game_over.is_some() {
            st.borrow_mut().new_game();
        }
        st.borrow_mut().new_hand();
        if !st.borrow().tells_on() && st.borrow().tells_enabled() {
            st.borrow_mut().toggle_tells();
        }
        for _ in 0..300 {
            if !st.borrow().in_hand {
                break;
            }
            if st.borrow().hero_turn() {
                let n = st.borrow().window().g.board.len();
                if n == 3 && !flop && st.borrow().tells_on() {
                    poker_ui::sync(&win, &st);
                    shot("flop_in_hand");
                    flop = true;
                    st.borrow_mut().fold();
                    if st.borrow().confirm.is_some() {
                        st.borrow_mut().confirm_ok();
                    }
                    poker_ui::sync(&win, &st);
                    if st.borrow().in_hand {
                        shot("after_folding");
                        folded = true;
                    }
                    continue;
                }
                let small = {
                    let a = st.borrow();
                    a.can_check() || a.snap.to_call(0) <= 8
                };
                if small {
                    st.borrow_mut().primary();
                } else {
                    st.borrow_mut().fold();
                }
                if st.borrow().confirm.is_some() {
                    st.borrow_mut().confirm_ok();
                }
                continue;
            }
            if st.borrow().bot_turn() {
                st.borrow_mut().bot_go();
                continue;
            }
            break;
        }
        if flop && folded {
            break;
        }
    }
    assert!(flop && folded, "flop {flop} folded {folded}");
}
