// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use biq_core::game::{bid_to_str, Phase};
use biq_core::models::*;
use biq_ui::together::Role;
use biq_ui::{headless, local, pad, paths, Ctl, MainWindow};
use iq_sgwplay::pads::SharedPads;
use slint::{ComponentHandle, Timer, TimerMode};
use std::cell::RefCell;
use std::path::{Path, PathBuf};
use std::process::{Child, Command};
use std::rc::Rc;
use std::time::{Duration, Instant};

fn check(ok: bool, what: &str, fails: &mut Vec<String>) {
    println!("{} {}", if ok { "ok  " } else { "FAIL" }, what);
    if !ok {
        fails.push(what.to_string());
    }
}

fn env(k: &str) -> String {
    std::env::var(k).unwrap_or_default()
}

fn put(dir: &Path, name: &str, kv: &[(String, String)]) {
    let text: String = kv.iter().map(|(k, v)| format!("{k}={v}\n")).collect();
    let _ = std::fs::create_dir_all(dir);
    let tmp = dir.join(format!("{name}.tmp"));
    let _ = std::fs::write(&tmp, text);
    let _ = std::fs::rename(&tmp, dir.join(name));
}

fn read_kv(path: &Path) -> std::collections::BTreeMap<String, String> {
    let mut m = std::collections::BTreeMap::new();
    for line in std::fs::read_to_string(path).unwrap_or_default().lines() {
        if let Some((k, v)) = line.split_once('=') {
            m.insert(k.to_string(), v.to_string());
        }
    }
    m
}

fn count_files(dir: &Path) -> usize {
    let mut n = 0;
    if let Ok(rd) = std::fs::read_dir(dir) {
        for e in rd.flatten() {
            let p = e.path();
            n += if p.is_dir() { count_files(&p) } else { 1 };
        }
    }
    n
}

fn parent() {
    let mut fails = vec![];
    let home_real = biq_ui::testenv::real_home();
    let base = home_real.join("sgw/out").join(format!("u6c_tp_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&base);
    let scratch_home = base.join("home");
    std::fs::create_dir_all(&scratch_home).unwrap();
    let real_bridge_before = count_files(&home_real.join("sgw/Bridge"));
    let envr = paths::find_env().expect("the data folder");
    let learned = paths::dev_learned_dir();

    let mut host = Command::new(std::env::current_exe().unwrap());
    host.env("BIQ_TP_ROLE", "host")
        .env("BIQ_TP_DIR", &base)
        .env("HOME", &scratch_home)
        .env("XDG_CONFIG_HOME", scratch_home.join(".config"))
        .env("XDG_DATA_HOME", scratch_home.join(".local/share"))
        .env("BIQ_DATA_DIR", &envr.data_dir)
        .env("BIQ_LOG_DIR", base.join("log_host"))
        .env("BIQ_CHILD_EXE", std::env::current_exe().unwrap())
        .env("SGW_SCREENS", "3")
        .env("BIQ_LAN", "0")
        .env("BIQ_TRICK_PAUSE_MS", "0")
        .env("IQ_LLM_BASE_URL", "http://127.0.0.1:9/v1")
        .env("IQ_LLM_KEEP_WARM", "0")
        .env_remove("SGW_CHILD")
        .env_remove("SGW_PLAN")
        .env_remove("SGW_LOBBY")
        .env_remove("SGW_PAD");
    if let Some(l) = learned {
        host.env("BIQ_LEARNED_INFER_DIR", l);
    }
    let mut child: Child = host.spawn().expect("spawn the host window");
    let t0 = Instant::now();
    let code = loop {
        if let Ok(Some(st)) = child.try_wait() {
            break st.code();
        }
        if t0.elapsed() > Duration::from_secs(700) {
            let _ = child.kill();
            let _ = child.wait();
            break None;
        }
        std::thread::sleep(Duration::from_millis(200));
    };
    println!("(the host window ended after {:.0} s)", t0.elapsed().as_secs_f64());
    check(code == Some(0), &format!("the host window ended cleanly ({code:?})"), &mut fails);

    let h = read_kv(&base.join("host.txt"));
    let c1 = read_kv(&base.join("child_1.txt"));
    let c3 = read_kv(&base.join("child_3.txt"));
    for (name, kv) in [("host (South)", &h), ("copy East", &c1), ("copy West", &c3)] {
        check(kv.get("done").map(String::as_str) == Some("true"), &format!("{name}: played the board to its end"), &mut fails);
        check(kv.get("auction").is_some_and(|a| !a.is_empty()), &format!("{name}: an auction ({})", kv.get("auction").cloned().unwrap_or_default()), &mut fails);
    }
    check(h.get("auction") == c1.get("auction") && h.get("auction") == c3.get("auction"), "all three windows show the same auction", &mut fails);
    check(h.get("plays") == c1.get("plays") && h.get("plays") == c3.get("plays") && h.get("plays").is_some_and(|p| p.split(',').count() == 52), "all three windows show the same 52 cards played", &mut fails);
    check(h.get("score") == c1.get("score") && h.get("score") == c3.get("score") && h.get("score").is_some(), &format!("all three windows agree on the result ({} / {})", h.get("title").cloned().unwrap_or_default(), h.get("score").cloned().unwrap_or_default()), &mut fails);
    for (name, kv) in [("host (South)", &h), ("copy East", &c1), ("copy West", &c3)] {
        let (b, c) = (kv.get("bid_presses").and_then(|v| v.parse::<usize>().ok()).unwrap_or(0), kv.get("card_presses").and_then(|v| v.parse::<usize>().ok()).unwrap_or(0));
        check(b >= 1, &format!("{name}: bid with injected pad presses ({b} bid presses, {c} card presses)"), &mut fails);
    }
    let cards: usize = [&h, &c1, &c3].iter().map(|kv| kv.get("card_presses").and_then(|v| v.parse::<usize>().ok()).unwrap_or(0)).sum();
    check(cards >= 15, &format!("cards were played with injected pad presses ({cards} presses in all)"), &mut fails);
    for (name, kv) in [("copy East", &c1), ("copy West", &c3)] {
        check(kv.get("masked").map(String::as_str) == Some("true"), &format!("{name}: never held another player's hand before the board was over (dummy's apart)"), &mut fails);
        check(kv.get("seat").is_some(), &format!("{name}: sat at seat {}", kv.get("seat").cloned().unwrap_or_default()), &mut fails);
        check(kv.get("is_copy").map(String::as_str) == Some("true"), &format!("{name}: is a copy of the program joined as a guest"), &mut fails);
    }
    check(c1.get("seat").map(String::as_str) == Some("E") && c3.get("seat").map(String::as_str) == Some("W"), "the copies sat in the lobby's seats (East, West)", &mut fails);
    check(h.get("copies").and_then(|v| v.parse::<usize>().ok()) == Some(2), "the host started two copies", &mut fails);
    check(h.get("room_shown").map(String::as_str) == Some("false"), "the host showed no waiting room (the copies sit down by themselves)", &mut fails);

    check(!scratch_home.join("sgw/Bridge").exists(), "the copies wrote nothing in ~/sgw/Bridge (scratch HOME)", &mut fails);
    check(!scratch_home.join(".config").exists() && !scratch_home.join(".local").exists(), "the copies wrote nothing in ~/.config or ~/.local (scratch HOME)", &mut fails);
    for seat in [1, 3] {
        let d = scratch_home.join(format!(".cache/sgw/copies/bridgeiq_seat{seat}"));
        check(count_files(&d) >= 1, &format!("copy seat {seat}: its own files are under {} ({} files)", d.display(), count_files(&d)), &mut fails);
    }
    check(count_files(&home_real.join("sgw/Bridge")) == real_bridge_before, "the player's real ~/sgw/Bridge is untouched", &mut fails);

    std::thread::sleep(Duration::from_secs(2));
    let pids: Vec<u32> = h.get("child_pids").map(|s| s.split(',').filter_map(|p| p.parse().ok()).collect()).unwrap_or_default();
    check(pids.len() == 2 && pids.iter().all(|p| !Path::new(&format!("/proc/{p}")).exists()), &format!("closing the host closed its copies (pids {pids:?})"), &mut fails);

    if fails.is_empty() {
        let _ = std::fs::remove_dir_all(&base);
    }
    println!("{}", if fails.is_empty() { "TOGETHER PADS TEST PASSED" } else { "TOGETHER PADS TEST FAILED" });
    biq_core::game::exit_clean(if fails.is_empty() { 0 } else { 1 });
}

struct Person {
    pad: String,
    pads: SharedPads,
    bid_presses: usize,
    card_presses: usize,
    first_call: bool,
    acted_len: usize,
    acted_cards: usize,
    masked: bool,
    shot_auction: bool,
    shot_play: bool,
    done_at: Option<Instant>,
    seat_label: String,
}

fn played_count(ctl: &Ctl) -> usize {
    let s = ctl.shared.lock().unwrap();
    s.game.as_ref().map_or(0, |g| g.board.tricks.iter().map(|t| t.cards.len()).sum::<usize>() + g.board.current_trick.as_ref().map_or(0, |t| t.cards.len()))
}

fn auction_len(ctl: &Ctl) -> usize {
    ctl.shared.lock().unwrap().game.as_ref().map_or(0, |g| g.board.auction.len())
}

fn window_main(role: &str, copy_seat: i64, pad_path: &str) {
    let dir = PathBuf::from(env("BIQ_TP_DIR"));
    let shots = std::env::var("BIQ_TEST_SHOTS").ok().map(PathBuf::from);
    let size = (1400u32, 860u32);
    let adapter = headless::install(size.0, size.1);
    let win = MainWindow::new().expect("window");
    win.show().expect("show");
    use slint::platform::WindowEvent;
    win.window().dispatch_event(WindowEvent::WindowActiveChanged(true));
    let ctl = Ctl::new(&win, paths::find_env(), 11);
    let pads = SharedPads::new();
    pads.plug(pad_path, "Test pad");
    pad::set_source(Box::new(pads.clone()));
    let is_copy = copy_seat >= 0;
    if is_copy {
        let r = iq_sgwplay::local::child_role(7777);
        assert!(ctl.start_child(r), "a copy");
    } else {
        let plan = r#"{"game":"bridgeiq","mode":"local","name":"Dana","seats":[
            {"index":0,"kind":"ai"},
            {"index":1,"kind":"here","device":"pad1","screen":1,"name":"Ben"},
            {"index":2,"kind":"here","device":"pad0","screen":0},
            {"index":3,"kind":"here","device":"pad2","screen":2,"name":"Cy"}]}"#;
        let plan = iq_sgwplay::seats::plan_from_text(plan).expect("a plan");
        ctl.apply_plan(&plan);
    }
    let pids: Vec<String> = ctl.shared.lock().unwrap().children.iter().map(|c| c.id().to_string()).collect();
    let room_shown = ctl.shared.lock().unwrap().net.as_ref().is_some_and(|n| n.room);
    let started = Instant::now();
    let person = Rc::new(RefCell::new(Person {
        pad: pad_path.to_string(),
        pads,
        bid_presses: 0,
        card_presses: 0,
        first_call: false,
        acted_len: usize::MAX,
        acted_cards: usize::MAX,
        masked: true,
        shot_auction: false,
        shot_play: false,
        done_at: None,
        seat_label: String::new(),
    }));
    let timer = Timer::default();
    let (w, c, p, role) = (win.as_weak(), ctl.clone(), person.clone(), role.to_string());
    let ad = adapter.clone();
    let dir2 = dir.clone();
    timer.start(TimerMode::Repeated, Duration::from_millis(30), move || {
        let Some(win) = w.upgrade() else { return };
        let mut me = p.borrow_mut();
        let limit = Duration::from_secs(if is_copy { 640 } else { 600 });
        if started.elapsed() > limit {
            let mut kv = vec![("done".to_string(), "false".to_string())];
            kv.push(("why".into(), "timeout".into()));
            put(&dir2, &format!("{}.txt", if is_copy { format!("child_{copy_seat}") } else { "host".into() }), &kv);
            let _ = slint::quit_event_loop();
            return;
        }
        let press = |me: &mut Person, name: &str| {
            me.pads.press(&me.pad, name);
            c.pad_tick(Instant::now());
        };
        let shot = |name: &str| {
            if let Some(d) = &shots {
                let _ = headless::render_png(&ad, size.0, size.1, &d.join(format!("u6c_{role}_{name}.png")));
            }
        };
        if is_copy {
            let s = c.shared.lock().unwrap();
            if let (Some(g), Some(Role::Guest(gs))) = (s.game.as_ref(), s.net.as_ref().map(|n| &n.role)) {
                if g.phase != Phase::Done {
                    let mine = gs.seat.unwrap_or(NORTH);
                    for seat in 0..4u8 {
                        let shown = g.board.hands[seat as usize].as_ref().is_some_and(|h| !h.cards.is_empty());
                        if shown && seat != mine && Some(seat) != g.dummy() {
                            me.masked = false;
                        }
                    }
                    me.seat_label = seat_to_char(mine).to_string();
                }
            }
        }
        let (phase, _tricks, thinking) = c.info();
        match phase {
            Some(Phase::Bidding) if !thinking && win.get_bidding_open() && win.get_can_pass() => {
                let len = auction_len(&c);
                if len == me.acted_len {
                    return;
                }
                me.acted_len = len;
                me.bid_presses += 1;
                if !me.first_call {
                    me.first_call = true;
                    press(&mut me, "down");
                    press(&mut me, "right");
                    if !me.shot_auction {
                        me.shot_auction = true;
                        shot("mid_auction_pad_frame");
                    }
                    press(&mut me, "a");
                    if auction_len(&c) == len {
                        press(&mut me, "x");
                    }
                } else {
                    press(&mut me, "x");
                }
            }
            Some(Phase::Play) if !thinking && win.get_can_next_card() => {
                press(&mut me, "a");
            }
            Some(Phase::Play) if !thinking && (win.get_play_south() || win.get_play_north()) => {
                let n = played_count(&c);
                if n == me.acted_cards {
                    return;
                }
                me.acted_cards = n;
                me.card_presses += 1;
                press(&mut me, "right");
                if !me.shot_play && n >= 8 {
                    me.shot_play = true;
                    shot("mid_play_card_lit");
                }
                press(&mut me, "a");
            }
            Some(Phase::Done) => {
                if me.done_at.is_none() {
                    me.done_at = Some(Instant::now());
                    let (auction, plays, score) = {
                        let s = c.shared.lock().unwrap();
                        let g = s.game.as_ref().unwrap();
                        let d = g.board.dealer;
                        let auction: Vec<String> = g.board.auction.iter().enumerate().map(|(i, b)| format!("{}:{}", seat_to_char(((d as usize + i) % 4) as Seat), bid_to_str(b))).collect();
                        let plays: Vec<String> = g.board.tricks.iter().flat_map(|t| t.cards.iter().map(|c| c.code52().to_string())).collect();
                        (auction.join(" "), plays.join(","), g.outcome.as_ref().map(|o| o.ns_score.to_string()).unwrap_or_default())
                    };
                    let mut kv = vec![
                        ("done".to_string(), "true".to_string()),
                        ("auction".into(), auction),
                        ("plays".into(), plays),
                        ("score".into(), score),
                        ("title".into(), win.get_result_title().to_string()),
                        ("bid_presses".into(), me.bid_presses.to_string()),
                        ("card_presses".into(), me.card_presses.to_string()),
                        ("masked".into(), me.masked.to_string()),
                        ("seat".into(), me.seat_label.clone()),
                        ("is_copy".into(), is_copy.to_string()),
                        ("copies".into(), pids.len().to_string()),
                        ("child_pids".into(), pids.join(",")),
                        ("room_shown".into(), room_shown.to_string()),
                    ];
                    kv.push(("last_key_bar".into(), format!("{}", win.get_pad_keys().iter().map(|k| format!("{} {}", k.key, k.text)).collect::<Vec<_>>().join(" | "))));
                    if is_copy {
                        let _ = c.save_match();
                        let _ = c.autosave_at_close();
                    }
                    put(&dir2, &format!("{}.txt", if is_copy { format!("child_{copy_seat}") } else { "host".into() }), &kv);
                }
                if !is_copy {
                    let both = dir2.join("child_1.txt").exists() && dir2.join("child_3.txt").exists();
                    if both || me.done_at.unwrap().elapsed() > Duration::from_secs(90) {
                        let _ = slint::quit_event_loop();
                    }
                } else if me.done_at.unwrap().elapsed() > Duration::from_secs(120) {
                    let _ = slint::quit_event_loop();
                }
            }
            _ => {}
        }
    });
    slint::run_event_loop().expect("event loop");
    drop(timer);
    ctl.shutdown();
    biq_core::game::exit_clean(0);
}

use slint::Model;

fn main() {
    biq_ui::testenv::isolate();
    if let Some(role) = iq_sgwplay::local::child_role(7777) {
        local::isolate_child(&role);
        window_main(&format!("copy{}", role.seat), role.seat, &role.pad.clone());
        return;
    }
    if env("BIQ_TP_ROLE") == "host" {
        window_main("host", -1, "pad0");
        return;
    }
    parent();
}
