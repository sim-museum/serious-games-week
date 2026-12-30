// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use biq_ui::{headless, paths, Ctl, MainWindow};
use slint::{ComponentHandle, Timer, TimerMode};
use std::cell::{Cell, RefCell};
use std::rc::Rc;
use std::time::Duration;

fn main() {
    let a: Vec<String> = std::env::args().collect();
    let dir = std::path::PathBuf::from(a.get(1).cloned().unwrap_or_else(|| "shots".into()));
    let board = a.get(2).and_then(|b| b.parse::<i64>().ok()).unwrap_or(3);
    let w = a.get(3).and_then(|b| b.parse::<u32>().ok()).unwrap_or(1800);
    let h = a.get(4).and_then(|b| b.parse::<u32>().ok()).unwrap_or(1000);
    let size = (w, h);
    std::fs::create_dir_all(&dir).unwrap();
    unsafe {
        if std::env::var_os("BIQ_LOG_DIR").is_none() {
            std::env::set_var("BIQ_LOG_DIR", dir.join("log"));
        }
    }
    let adapter = headless::install(size.0, size.1);
    let win = MainWindow::new().expect("window");
    win.show().expect("show");
    let ctl = Ctl::new(&win, paths::find_env(), board);
    let shot = {
        let adapter = adapter.clone();
        let dir = dir.clone();
        Rc::new(move |name: &str| {
            let p = dir.join(name);
            match headless::render_png(&adapter, size.0, size.1, &p) {
                Ok(()) => println!("saved {}", p.display()),
                Err(e) => println!("shot {name} failed: {e}"),
            }
        })
    };

    let hook: Rc<dyn Fn(Rc<Cell<bool>>)> = {
        let ctl = ctl.clone();
        let win_w = win.as_weak();
        let shot = shot.clone();
        Rc::new(move |busy: Rc<Cell<bool>>| {
            ctl.open_eval();
            let win_w = win_w.clone();
            let ctl = ctl.clone();
            let shot = shot.clone();
            Timer::single_shot(Duration::from_millis(400), move || {
                let Some(win) = win_w.upgrade() else { return };
                shot("rust_u3_5_evaluate_dialog.png");
                win.set_eval_sel(2 * 4 + 1);
                ctl.eval_run(false);
                let poll = Rc::new(Timer::default());
                let poll2 = poll.clone();
                let win_w = win_w.clone();
                let shot = shot.clone();
                let t0 = std::time::Instant::now();
                poll.start(TimerMode::Repeated, Duration::from_millis(100), move || {
                    let Some(win) = win_w.upgrade() else { return };
                    if win.get_overlay_open() || t0.elapsed() > Duration::from_secs(40) {
                        shot("rust_u3_6_evaluate_result.png");
                        win.set_overlay_open(false);
                        win.invoke_focus_host();
                        busy.set(false);
                        poll2.stop();
                    }
                });
                std::mem::forget(poll);
            });
        })
    };
    let r = headless::play_board_hooked(&win, &ctl, adapter.clone(), size, Some(dir.clone()), Duration::from_secs(1800), false, Some(hook));
    println!("{:#?}", (r.finished, r.timed_out, r.title.clone()));

    let stage = Rc::new(RefCell::new(0u32));
    let timer = Timer::default();
    let t0 = std::time::Instant::now();
    {
        let ctl = ctl.clone();
        let shot = shot.clone();
        let stage = stage.clone();
        let win_w = win.as_weak();
        timer.start(TimerMode::Repeated, Duration::from_millis(100), move || {
            let ready = {
                let s = ctl.shared.lock().unwrap();
                s.after.steps.is_some() && s.after.dd.is_some()
            };
            let mut st = stage.borrow_mut();
            if !ready && t0.elapsed() < Duration::from_secs(120) {
                return;
            }
            match *st {
                0 => {
                    shot("rust_u3_1_score.png");
                    ctl.open_review(true);
                    *st = 1;
                }
                1 => {
                    shot("rust_u3_2_ddreview_first_error.png");
                    ctl.review_jump(26);
                    if let Some(w) = win_w.upgrade() {
                        w.set_rv_list(false);
                    }
                    *st = 2;
                }
                2 => {
                    shot("rust_u3_3_ddreview_mid.png");
                    ctl.close_review();
                    if let Some(w) = win_w.upgrade() {
                        w.set_rv_list(true);
                    }
                    ctl.open_review(false);
                    ctl.review_jump(26);
                    *st = 3;
                }
                3 => {
                    shot("rust_u3_4_review_mid.png");
                    let _ = slint::quit_event_loop();
                    *st = 4;
                }
                _ => {}
            }
        });
    }
    slint::run_event_loop().expect("event loop");
    drop(timer);
    biq_core::game::exit_clean(if r.finished { 0 } else { 1 });
}
