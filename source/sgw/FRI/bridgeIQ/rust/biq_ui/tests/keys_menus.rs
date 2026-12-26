// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
#[path = "common/walk.rs"]
mod walk;
use biq_core::game::Phase;
use biq_ui::{headless, mnemonics, paths, Ctl, MainWindow};
use slint::platform::WindowEvent;
use slint::{ComponentHandle, LogicalPosition, Model, Timer, TimerMode};
use std::rc::Rc;
use std::time::{Duration, Instant};

fn check(ok: bool, what: &str, fails: &mut Vec<String>) {
    println!("{} {}", if ok { "ok  " } else { "FAIL" }, what);
    if !ok {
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

fn key(win: &MainWindow, t: &str, ctrl: bool, alt: bool) -> bool {
    win.invoke_key(t.into(), ctrl, alt, false, false, false, false)
}

fn check_menus(win: &MainWindow, ctl: &Ctl, what: &str, fails: &mut Vec<String>) -> usize {
    let menus = win.get_menus();
    let bar = ctl.menu_bar();
    let mut heads: Vec<String> = vec![];
    let mut items_n = 0usize;
    let mut reached = 0usize;
    let mut keys: Vec<String> = vec![];
    for (mi, d) in menus.iter().enumerate() {
        check(!d.mn.is_empty() && format!("{}{}{}", d.pre, d.mn, d.post) == d.title.as_str(), &format!("{what}: heading {} has its letter ({})", d.title, d.mn), fails);
        heads.push(d.mn.to_lowercase());
        let mut own: Vec<String> = vec![];
        for it in d.items.iter().filter(|it| !it.separator) {
            items_n += 1;
            let ok = !it.mn.is_empty() && format!("{}{}{}", it.pre, it.mn, it.post) == it.text.as_str();
            check(ok, &format!("{what}: {} > {} has its letter (pre {:?} mn {:?} post {:?})", d.title, it.text, it.pre, it.mn, it.post), fails);
            own.push(it.mn.to_lowercase());
            if it.enabled {
                let got = mnemonics::item_of_letter(&bar, mi, &it.mn);
                if got == Some(it.id as usize) {
                    reached += 1;
                } else {
                    check(false, &format!("{what}: {} > {}: the letter {} reaches {:?}, not {}", d.title, it.text, it.mn, got, it.id), fails);
                }
            }
            if !it.key.is_empty() {
                keys.push(format!("{}", it.key));
            }
        }
        let n = own.len();
        let listing: Vec<String> = d.items.iter().filter(|it| !it.separator).map(|it| format!("{}[{}]", it.text, it.mn)).collect();
        own.sort();
        own.dedup();
        if own.len() != n || d.items.iter().any(|it| !it.separator && it.mn.is_empty()) {
            println!("MENU {}: {}", d.title, listing.join(" | "));
        }
        check(own.len() == n, &format!("{what}: {}: no two items share a letter", d.title), fails);
    }
    let n = heads.len();
    heads.sort();
    heads.dedup();
    check(n >= 5 && heads.len() == n, &format!("{what}: {n} headings, no two share a letter"), fails);
    for (mi, d) in menus.iter().enumerate() {
        let seq = win.get_menu_open_seq();
        check(key(win, &d.mn, false, true), &format!("{what}: Alt+{} is used", d.mn), fails);
        check(win.get_menu_open_which() == mi as i32 && win.get_menu_open_seq() == seq + 1, &format!("{what}: Alt+{} opens {}", d.mn, d.title), fails);
        if win.get_menu_open_which() != mi as i32 {
            println!("     {what}: the Alt letters now: {:?}", biq_ui::altkeys::current().iter().map(|e| format!("{}={}", e.letter, e.label)).collect::<Vec<_>>());
        }
        headless::press(win, "\u{1b}");
    }
    let mut sorted = keys.clone();
    sorted.sort();
    let all = sorted.len();
    sorted.dedup();
    let mut by_key: std::collections::BTreeMap<String, std::collections::BTreeSet<i32>> = Default::default();
    for d in menus.iter() {
        for it in d.items.iter().filter(|it| !it.separator && !it.key.is_empty()) {
            by_key.entry(it.key.to_string()).or_default().insert(it.id);
        }
    }
    let clash: Vec<_> = by_key.iter().filter(|(_, ids)| ids.len() > 1).collect();
    check(clash.is_empty(), &format!("{what}: no key is shared by two commands ({all} keys, clashes {clash:?})"), fails);
    println!("{what}: {items_n} items, {reached} enabled ones reached by their letters");
    reached
}

fn tip_of(win: &MainWindow, label: &str) -> Option<String> {
    let els = walk::elements(win);
    let b = els.iter().find(|e| (e.id == "DarkButton::lbl" || e.id == "FlowChip::lbl") && e.text == label && e.w > 0.0)?.clone();
    win.window().dispatch_event(WindowEvent::PointerMoved { position: LogicalPosition::new(b.x + b.w / 2.0, b.y + b.h / 2.0) });
    let after = walk::texts(win);
    win.window().dispatch_event(WindowEvent::PointerMoved { position: LogicalPosition::new(1.0, 200.0) });
    after.into_iter().find(|t| t.starts_with(&format!("{label}: ")) || (label == "New deal ▸" && t.starts_with("Next deal: ")))
}

fn main() {
    biq_ui::testenv::isolate();
    let size = (1400u32, 900u32);
    let tmp = std::env::temp_dir().join(format!("biq_fria_b5_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&tmp);
    std::fs::create_dir_all(&tmp).unwrap();
    unsafe {
        std::env::set_var("BIQ_TRICK_PAUSE_MS", "0");
        std::env::set_var("BIQ_LOG_DIR", tmp.join("log"));
        std::env::set_var("BIQ_BLUNDER_CHECK", "0");
        std::env::set_var("BIQ_LAN", "0");
        std::env::set_var("IQ_LLM_KEEP_WARM", "0");
        std::env::set_var("IQ_LLM_BASE_URL", biq_ui::fake_llm::DEAD_URL);
    }
    let mut fails: Vec<String> = vec![];
    let _adapter = headless::install(size.0, size.1);
    let win = MainWindow::new().expect("window");
    win.show().expect("show");
    let ctl = Ctl::new(&win, paths::find_env(), 3);
    ctl.start();

    check_menus(&win, &ctl, "table", &mut fails);

    let help = win.get_menus().iter().position(|d| d.title == "Help").unwrap() as i32;
    check(!win.invoke_menu_letter(help, "#".into()), "a letter no item has does nothing", &mut fails);
    let keys_letter = win.get_menus().row_data(help as usize).unwrap().items.iter().find(|it| it.text == "Keys").map(|it| it.mn.to_string()).unwrap();
    check(win.invoke_menu_letter(help, keys_letter.as_str().into()) && win.get_overlay_open() && win.get_overlay_title().as_str() == "Keys", "Help > its letter for Keys opens the Keys list", &mut fails);
    let keys_text = win.get_overlay_text().to_string();
    for want in ["Ctrl+A", "Ctrl+R", "Ctrl+M", "Ctrl+I", "Ctrl+E", "Ctrl+3", "Ctrl+D", "Space", "Alt + the underlined letter"] {
        check(keys_text.contains(want), &format!("the Keys list names {want}"), &mut fails);
    }
    headless::press(&win, "\u{1b}");

    for label in ["Next deal", "Next card", "Hint", "Undo", "Claim", "Evaluate", "Autoplay", "Review", "Scores", "Compare", "DD review"] {
        let t = tip_of(&win, label);
        let ok = t.as_ref().map(|t| t.contains("Ctrl+") || t.contains("Space")).unwrap_or(false);
        check(ok, &format!("the {label} button's tip names its key ({t:?})"), &mut fails);
    }

    check(!ctl.command_enabled(15) && !win.get_review_open(), "Review is greyed out before the board is over", &mut fails);
    key(&win, "r", true, false);
    check(!win.get_review_open(), "Ctrl+R does nothing while Review is greyed out", &mut fails);
    key(&win, "d", true, false);
    check(!win.get_review_open(), "Ctrl+D does nothing while DD review is greyed out", &mut fails);
    key(&win, "i", true, false);
    check(!win.get_overlay_open() && ctl.shared.lock().unwrap().ai_run.is_none(), "Ctrl+I does nothing when the AI hint is not offered", &mut fails);

    check(key(&win, "a", true, false), "Ctrl+A is used", &mut fails);
    check(win.get_autoplay_on(), "Ctrl+A switches Autoplay on", &mut fails);
    let c2 = ctl.clone();
    let ok = wait_until(Duration::from_secs(900), move || {
        let s = c2.shared.lock().unwrap();
        s.game.as_ref().map(|g| g.phase == Phase::Done).unwrap_or(false) && s.rooms.closed.is_some() && s.after.steps.is_some()
    });
    check(ok, "the board finished", &mut fails);
    win.invoke_score_close();
    key(&win, "r", true, false);
    check(win.get_review_open(), "Ctrl+R opens Review on the finished board", &mut fails);
    headless::press(&win, "\u{1b}");
    check(!win.get_review_open(), "Esc closes it", &mut fails);
    key(&win, "d", true, false);
    check(win.get_review_open(), "Ctrl+D opens DD review", &mut fails);
    headless::press(&win, "\u{1b}");
    key(&win, "m", true, false);
    check(win.get_scores_open() || ctl.shared.lock().unwrap().scores.open, "Ctrl+M opens Scores", &mut fails);
    headless::press(&win, "\u{1b}");
    key(&win, "3", true, false);
    check(win.get_cmp_open(), "Ctrl+3 opens Compare", &mut fails);
    headless::press(&win, "\u{1b}");

    ctl.net_host("Tester", 2, 0, "", vec![0, 1, 3]);
    check(ctl.shared.lock().unwrap().net.is_some(), "a hosted network table is up", &mut fails);
    check_menus(&win, &ctl, "network table", &mut fails);
    let _ = std::fs::remove_dir_all(&tmp);
    println!("{}", if fails.is_empty() { "keys_menus: all ok".to_string() } else { format!("keys_menus: {} FAIL", fails.len()) });
    biq_core::game::exit_clean(if fails.is_empty() { 0 } else { 1 });
}
