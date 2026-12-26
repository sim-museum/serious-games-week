// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
#[path = "common/walk.rs"]
mod walk;
use biq_core::game::Phase;
use biq_ui::{headless, paths, Ctl, MainWindow};
use slint::{ComponentHandle, PhysicalSize, Timer, TimerMode};
use std::rc::Rc;
use std::time::{Duration, Instant};

fn check(ok: bool, what: &str, fails: &mut Vec<String>) {
    if !ok {
        println!("FAIL {what}");
        fails.push(what.to_string());
    }
}

fn wait_until(limit: Duration, done: impl Fn() -> bool + 'static) -> bool {
    let timer = Timer::default();
    let t0 = Instant::now();
    let ok = Rc::new(std::cell::Cell::new(false));
    let ok2 = ok.clone();
    timer.start(TimerMode::Repeated, Duration::from_millis(20), move || {
        if done() {
            ok2.set(true);
            let _ = slint::quit_event_loop();
        } else if t0.elapsed() > limit {
            let _ = slint::quit_event_loop();
        }
    });
    slint::run_event_loop().expect("event loop");
    drop(timer);
    ok.get()
}

const SIZES: [(u32, u32); 8] = [(1000, 700), (1060, 720), (1180, 760), (1280, 800), (1400, 860), (1600, 900), (1920, 1080), (1920, 700)];
const BUTTONS: [&str; 6] = ["Next deal", "Compare", "Review", "DD review", "AI analysis", "Close"];

fn main() {
    biq_ui::testenv::isolate();
    let tmp = std::env::temp_dir().join(format!("biq_fria_b11_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&tmp);
    std::fs::create_dir_all(&tmp).unwrap();
    unsafe {
        std::env::set_var("BIQ_TRICK_PAUSE_MS", "0");
        std::env::set_var("BIQ_LOG_DIR", tmp.join("log"));
        std::env::set_var("BIQ_BLUNDER_CHECK", "0");
        std::env::set_var("IQ_LLM_KEEP_WARM", "0");
        std::env::set_var("IQ_LLM_BASE_URL", biq_ui::fake_llm::DEAD_URL);
    }
    let shots = std::env::var("BIQ_TEST_SHOTS").ok().map(std::path::PathBuf::from);
    let mut fails: Vec<String> = vec![];
    let adapter = headless::install(1400, 860);
    let win = MainWindow::new().expect("window");
    win.show().expect("show");
    let ctl = Ctl::new(&win, paths::find_env(), 3);
    ctl.start();
    win.invoke_autoplay();
    let c2 = ctl.clone();
    let ok = wait_until(Duration::from_secs(900), move || {
        let s = c2.shared.lock().unwrap();
        s.game.as_ref().map(|g| g.phase == Phase::Done).unwrap_or(false) && s.rooms.closed.is_some() && s.after.steps.is_some()
    });
    check(ok, "the board finished", &mut fails);
    check(win.get_score_open(), "the board-finished dialog is open", &mut fails);
    let mut buttons_seen = 0usize;
    for ai in [true, false] {
        win.set_ai_on(ai);
        for size in SIZES {
            adapter.set_size(PhysicalSize::new(size.0, size.1));
            win.window().set_size(PhysicalSize::new(size.0, size.1));
            let (w, h) = (size.0 as f32, size.1 as f32);
            let els = walk::elements(&win);
            let dlg = els.iter().find(|e| e.kind == "ScoreDialog").cloned();
            let Some(dlg) = dlg else {
                check(false, &format!("{}x{} ai={ai}: the dialog element is found (kinds seen: {:?})", size.0, size.1, els.iter().map(|e| e.kind.clone()).collect::<std::collections::BTreeSet<_>>().into_iter().take(40).collect::<Vec<_>>()), &mut fails);
                continue;
            };
            let ctx = format!("{}x{} ai={ai}: dialog x {:.0}..{:.0} y {:.0}..{:.0}", size.0, size.1, dlg.x, dlg.right(), dlg.y, dlg.bottom());
            check(dlg.x >= 0.0 && dlg.right() <= w && dlg.y >= 0.0 && dlg.bottom() <= h, &format!("{ctx}: the dialog lies inside the window"), &mut fails);
            let mut found = 0;
            for name in BUTTONS {
                let want = name == "Next deal" || name == "Compare" || name == "Review" || name == "DD review" || name == "Close" || (name == "AI analysis" && ai);
                let hit = els.iter().find(|e| e.id == "DlgButton::lbl" && e.text.starts_with(name) && e.x >= dlg.x - 2.0 && e.y >= dlg.y && e.y <= dlg.bottom());
                match (hit, want) {
                    (Some(b), true) => {
                        found += 1;
                        check(b.x >= dlg.x && b.right() <= dlg.right(), &format!("{ctx}: button {name} x {:.0}..{:.0} lies inside the dialog", b.x, b.right()), &mut fails);
                        check(b.right() <= w && b.bottom() <= dlg.bottom() && b.bottom() <= h, &format!("{ctx}: button {name} lies inside the window and the dialog (bottom {:.0})", b.bottom()), &mut fails);
                    }
                    (None, true) => {
                        let any: Vec<_> = els.iter().filter(|e| e.text.contains(name)).map(|e| format!("{} {:?} ({:.0},{:.0} {:.0}x{:.0})", e.kind, e.id, e.x, e.y, e.w, e.h)).collect();
                        check(false, &format!("{ctx}: button {name} is shown (elements with that text: {any:?})"), &mut fails)
                    }
                    (Some(_), false) => check(false, &format!("{ctx}: button {name} is hidden"), &mut fails),
                    (None, false) => {}
                }
            }
            band_check(&els, &dlg, &ctx, &mut fails);
            buttons_seen += found;
            check(found == if ai { 6 } else { 5 }, &format!("{ctx}: {found} buttons found"), &mut fails);
            if let (Some(d), true) = (&shots, ai && (size == SIZES[0] || size == SIZES[6])) {
                let _ = headless::render_png(&adapter, size.0, size.1, &d.join(format!("dialog_fit_{}x{}.png", size.0, size.1)));
            }
        }
    }
    let real_head = win.get_score_imp_head();
    println!("IMP band: {real_head:?} / {:?}", win.get_score_imp_sub());
    check(!real_head.contains("against the computer table") && real_head.len() < 60, "the band's wording is short", &mut fails);
    for size in [SIZES[0], SIZES[6]] {
        adapter.set_size(PhysicalSize::new(size.0, size.1));
        win.window().set_size(PhysicalSize::new(size.0, size.1));
        win.set_score_imp_head("-12 IMPs: the computer table did better on this board, by a long way, in every part of the auction and the play".into());
        let els = walk::elements(&win);
        let dlg = els.iter().find(|e| e.kind == "ScoreDialog").cloned().unwrap();
        let ctx = format!("{}x{} long heading", size.0, size.1);
        let hd = els.iter().find(|e| e.id.ends_with("imp-hd")).cloned();
        check(hd.as_ref().is_some_and(|h| h.h > 36.0), &format!("{ctx}: it wraps onto two lines (height {:?})", hd.as_ref().map(|h| h.h)), &mut fails);
        check(dlg.y >= 0.0 && dlg.bottom() <= size.1 as f32 && dlg.h >= 538.0, &format!("{ctx}: the box makes room ({:.0} high) and stays in the window", dlg.h), &mut fails);
        band_check(&els, &dlg, &ctx, &mut fails);
        if let Some(d) = &shots {
            let _ = headless::render_png(&adapter, size.0, size.1, &d.join(format!("imp_band_long_{}x{}.png", size.0, size.1)));
        }
        win.set_score_imp_head(real_head.clone());
        if let Some(d) = &shots {
            let _ = headless::render_png(&adapter, size.0, size.1, &d.join(format!("imp_band_{}x{}.png", size.0, size.1)));
        }
    }
    win.set_score_open(false);
    ctl.run_command(biq_ui::C_SCORES);
    for size in [SIZES[0], SIZES[6]] {
        adapter.set_size(PhysicalSize::new(size.0, size.1));
        win.window().set_size(PhysicalSize::new(size.0, size.1));
        let sum = win.get_sc_summary().to_string();
        let els = walk::elements(&win);
        let line = els.iter().find(|e| e.text == sum).cloned();
        check(line.as_ref().is_some_and(|l| sum.chars().count() as f32 * 9.0 <= l.w), &format!("{}x{}: the Scores summary {sum:?} fits its line ({:?} px)", size.0, size.1, line.as_ref().map(|l| l.w)), &mut fails);
        if let Some(d) = &shots {
            let _ = headless::render_png(&adapter, size.0, size.1, &d.join(format!("scores_summary_{}x{}.png", size.0, size.1)));
        }
    }
    println!("dialog_fit: {} button positions checked, {}", buttons_seen, if fails.is_empty() { "all ok".to_string() } else { format!("{} FAIL", fails.len()) });
    let _ = std::fs::remove_dir_all(&tmp);
    biq_core::game::exit_clean(if fails.is_empty() { 0 } else { 1 });
}

fn band_check(els: &[walk::El], dlg: &walk::El, ctx: &str, fails: &mut Vec<String>) {
    let find = |id: &str| els.iter().find(|e| e.id.ends_with(id) && e.y >= dlg.y && e.y <= dlg.bottom()).cloned();
    let (Some(band), Some(hd), Some(sb)) = (find("imp-band"), find("imp-hd"), find("imp-sb")) else {
        check(false, &format!("{ctx}: the IMP band's parts are found ({:?})", els.iter().filter(|e| e.id.contains("imp")).map(|e| e.id.clone()).collect::<Vec<_>>()), fails);
        return;
    };
    let contract = els.iter().find(|e| e.text == "Contract:" && e.y >= dlg.y && e.y <= dlg.bottom()).cloned();
    check(hd.bottom() <= sb.y + 0.5 && sb.bottom() <= band.bottom() + 0.5 && hd.x >= band.x && hd.right() <= band.right() + 0.5, &format!("{ctx}: heading {:.0}..{:.0} and session line {:.0}..{:.0} stack inside the band ..{:.0}", hd.y, hd.bottom(), sb.y, sb.bottom(), band.bottom()), fails);
    check(contract.is_some_and(|c| c.y >= band.bottom()), &format!("{ctx}: the contract box starts under the band"), fails);
}
