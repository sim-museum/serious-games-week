// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use biq_core::game::Phase;
use biq_core::models::{seat_to_char, suit_to_char};
use biq_ui::{headless, local, pad, paths, Ctl, MainWindow, PadPtr};
use iq_sgwplay::pads::SharedPads;
use slint::{ComponentHandle, Model, Timer, TimerMode};
use std::cell::RefCell;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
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
    let text: String = kv.iter().map(|(k, v)| format!("{k}={}\n", v.replace('\n', " / "))).collect();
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

fn spawn_pair(mode: &str, base: &Path) -> Child {
    let home = base.join("home");
    std::fs::create_dir_all(&home).unwrap();
    let envr = paths::find_env().expect("the data folder");
    let mut host = Command::new(std::env::current_exe().unwrap());
    host.env("BIQ_CN_ROLE", "host")
        .env("BIQ_CN_MODE", mode)
        .env("BIQ_CN_DIR", base)
        .env("HOME", &home)
        .env("XDG_CONFIG_HOME", home.join(".config"))
        .env("XDG_DATA_HOME", home.join(".local/share"))
        .env("XDG_CACHE_HOME", home.join(".cache"))
        .env("BIQ_DATA_DIR", &envr.data_dir)
        .env("BIQ_LOG_DIR", base.join("log_host"))
        .env("BIQ_CHILD_EXE", std::env::current_exe().unwrap())
        .env("SGW_SCREENS", "2")
        .env("SGW_OFF", "1")
        .env("BIQ_LAN", "0")
        .env("BIQ_TRICK_PAUSE_MS", "0")
        .env("BIQ_BLUNDER_CHECK", "0")
        .env("IQ_LLM_BASE_URL", "http://127.0.0.1:9/v1")
        .env("IQ_LLM_KEEP_WARM", "0")
        .env_remove("ANTHROPIC_API_KEY")
        .env_remove("SGW_CHILD")
        .env_remove("SGW_PLAN")
        .env_remove("SGW_LOBBY")
        .env_remove("SGW_PAD")
        .stdout(Stdio::from(std::fs::File::create(base.join("host.out")).unwrap()))
        .stderr(Stdio::from(std::fs::File::create(base.join("host.err")).unwrap()));
    if let Some(l) = paths::dev_learned_dir() {
        host.env("BIQ_LEARNED_INFER_DIR", l);
    }
    host.spawn().expect("spawn the host window")
}

fn parent() {
    let mut fails = vec![];
    let home_real = biq_ui::testenv::real_home();
    let modes: Vec<String> = std::env::var("BIQ_CN_MODES").ok().filter(|v| !v.is_empty()).map(|v| v.split(',').map(String::from).collect()).unwrap_or_else(|| vec!["guest_first".into(), "host_first".into(), "host_button".into()]);
    let real_bridge = home_real.join("sgw/Bridge");
    let real_before = std::fs::read_dir(&real_bridge).map(|d| d.count()).unwrap_or(0);
    let mut runs: Vec<(String, PathBuf, Child)> = vec![];
    for m in &modes {
        let base = home_real.join("sgw/out").join(format!("couch_next_{}_{m}", std::process::id()));
        let _ = std::fs::remove_dir_all(&base);
        std::fs::create_dir_all(&base).unwrap();
        let c = spawn_pair(m, &base);
        runs.push((m.clone(), base, c));
    }
    let t0 = Instant::now();
    let mut codes: Vec<Option<i32>> = vec![None; runs.len()];
    let mut ended = vec![false; runs.len()];
    while ended.iter().any(|e| !e) && t0.elapsed() < Duration::from_secs(900) {
        for (i, (_, _, c)) in runs.iter_mut().enumerate() {
            if !ended[i] {
                if let Ok(Some(st)) = c.try_wait() {
                    ended[i] = true;
                    codes[i] = st.code();
                }
            }
        }
        std::thread::sleep(Duration::from_millis(250));
    }
    for (i, (_, _, c)) in runs.iter_mut().enumerate() {
        if !ended[i] {
            let _ = c.kill();
            let _ = c.wait();
        }
    }
    println!("(the pairs ended after {:.0} s)", t0.elapsed().as_secs_f64());
    for (i, (m, base, _)) in runs.iter().enumerate() {
        let h = read_kv(&base.join("host.txt"));
        let c = read_kv(&base.join("copy.txt"));
        let err = std::fs::read_to_string(base.join("host.err")).unwrap_or_default();
        let seat_log = std::fs::read_to_string(base.join("home/.cache/sgw/bridgeiq_seat1.log")).unwrap_or_default();
        let crash: Vec<String> = std::fs::read_dir(base.join("home/.cache/sgw")).map(|d| d.flatten().map(|e| e.file_name().to_string_lossy().to_string()).filter(|n| n.contains("crash")).collect()).unwrap_or_default();
        println!("--- {m}: host {h:?}\n--- {m}: copy {c:?}");
        for (what, text) in [("host", &err), ("copy", &seat_log)] {
            if let Some(p) = text.find("panicked") {
                println!("--- {m}: {what} PANIC: {}", &text[p.saturating_sub(200)..(p + 600).min(text.len())]);
            }
        }
        check(codes[i] == Some(0), &format!("{m}: the host window ended cleanly ({:?})", codes[i]), &mut fails);
        check(!err.contains("panicked") && !seat_log.contains("panicked") && crash.is_empty(), &format!("{m}: no panic in either copy (crash reports: {crash:?})"), &mut fails);
        check(h.get("done1").map(String::as_str) == Some("true") && c.get("done1").map(String::as_str) == Some("true"), &format!("{m}: both windows played board 1 to its end"), &mut fails);
        check(h.get("board2").map(String::as_str) == Some("true"), &format!("{m}: the host got board 2 ({})", h.get("b2").cloned().unwrap_or_default()), &mut fails);
        check(c.get("board2").map(String::as_str) == Some("true"), &format!("{m}: the copy got board 2 ({})", c.get("b2").cloned().unwrap_or_default()), &mut fails);
        check(h.get("b2") == c.get("b2"), &format!("{m}: both show the same board 2"), &mut fails);
        check(c.get("dd").map(String::as_str) == Some("ok"), &format!("{m}: the copy's end-of-board box has the double-dummy table ({})", c.get("dd").cloned().unwrap_or_default()), &mut fails);
        check(c.get("full").map(String::as_str) == Some("true"), &format!("{m}: the copy holds the whole deal at the end ({})", c.get("full").cloned().unwrap_or_default()), &mut fails);
        let log = c.get("log").cloned().unwrap_or_default();
        check(log.starts_with("Logged by the host to ") && log.contains("log_host"), &format!("{m}: the copy says where the host logged the board ({log})"), &mut fails);
        check(c.get("own_log").map(String::as_str) == Some("0"), &format!("{m}: the copy wrote no log of its own ({} files)", c.get("own_log").cloned().unwrap_or_default()), &mut fails);
        check(h.get("dd").map(String::as_str) == Some("ok"), &format!("{m}: the host's end-of-board box has the double-dummy table too"), &mut fails);
        check(c.get("bl_seen").map(String::as_str) == Some("true"), &format!("{m}: the copy's call raised the blunder box"), &mut fails);
        check(c.get("bl_ptr0").map(String::as_str) == Some("600"), &format!("{m}: the pad frame starts on Hint ({})", c.get("bl_ptr0").cloned().unwrap_or_default()), &mut fails);
        check(c.get("bl_moves").map(String::as_str) == Some("601,602,601"), &format!("{m}: right, right, left move the frame over the buttons ({})", c.get("bl_moves").cloned().unwrap_or_default()), &mut fails);
        let keys = c.get("bl_keys").cloned().unwrap_or_default();
        check(keys.contains("press Hint") && keys.contains("Cancel") && !keys.contains("choose a bid"), &format!("{m}: the key bar shows the box's keys ({keys})"), &mut fails);
        check(c.get("bl_b_closed").map(String::as_str) == Some("true"), &format!("{m}: B is Cancel (the box closed, nothing called)"), &mut fails);
        check(c.get("bl_a_hint").map(String::as_str) == Some("true"), &format!("{m}: A on Hint pressed Hint (the box closed)"), &mut fails);
        check(h.get("bl_seen").map(String::as_str) == Some("false"), &format!("{m}: the host's window never showed the copy's box"), &mut fails);
        check(c.get("sd_ptr0").map(String::as_str) == Some("700"), &format!("{m}: the end-of-board box's pad frame starts on Ready ({})", c.get("sd_ptr0").cloned().unwrap_or_default()), &mut fails);
        let sd_keys = c.get("sd_keys").cloned().unwrap_or_default();
        check(sd_keys.contains("D-pad") && sd_keys.contains("press Ready"), &format!("{m}: the end-of-board key bar ({sd_keys})"), &mut fails);
        check(c.get("sd_move").is_some_and(|v| v != "700" && !v.is_empty()), &format!("{m}: the d-pad moves the end-of-board frame ({})", c.get("sd_move").cloned().unwrap_or_default()), &mut fails);
        if fails.is_empty() {
            let _ = std::fs::remove_dir_all(base);
        }
    }
    let real_after = std::fs::read_dir(&real_bridge).map(|d| d.count()).unwrap_or(0);
    check(real_after == real_before, "the player's real ~/sgw/Bridge is untouched", &mut fails);
    println!("{}", if fails.is_empty() { "COUCH NEXT TEST PASSED" } else { "COUCH NEXT TEST FAILED" });
    biq_core::game::exit_clean(if fails.is_empty() { 0 } else { 1 });
}

#[derive(Default)]
struct Person {
    kv: Vec<(String, String)>,
    acted_len: usize,
    acted_cards: usize,
    claimed_at: Option<Instant>,
    claims: usize,
    direct: usize,
    gate_noted: bool,
    done_at: Option<Instant>,
    b1: i64,
    vote_seen_at: Option<Instant>,
    voted: bool,
    board2: bool,
    bl_count: usize,
    bl_seen: bool,
    sd_checked: bool,
    reported: bool,
    copy_wait: Option<Instant>,
}

impl Person {
    fn set(&mut self, k: &str, v: impl Into<String>) {
        let v = v.into();
        if let Some(e) = self.kv.iter_mut().find(|(a, _)| a == k) {
            e.1 = v;
        } else {
            self.kv.push((k.to_string(), v));
        }
    }
}

fn played(ctl: &Ctl) -> usize {
    let s = ctl.shared.lock().unwrap();
    s.game.as_ref().map_or(0, |g| g.board.tricks.iter().map(|t| t.cards.len()).sum::<usize>() + g.board.current_trick.as_ref().map_or(0, |t| t.cards.len()))
}

fn auction_len(ctl: &Ctl) -> usize {
    ctl.shared.lock().unwrap().game.as_ref().map_or(0, |g| g.board.auction.len())
}

fn keys(win: &MainWindow) -> String {
    win.get_pad_keys().iter().map(|k| format!("{} {}", k.key, k.text)).collect::<Vec<_>>().join(" | ")
}

fn window_main(is_copy: bool) {
    let mode = env("BIQ_CN_MODE");
    let dir = PathBuf::from(env("BIQ_CN_DIR"));
    let shots = std::env::var("BIQ_TEST_SHOTS").ok().map(PathBuf::from);
    let size = (1400u32, 860u32);
    let adapter = headless::install(size.0, size.1);
    let win = MainWindow::new().expect("window");
    win.show().expect("show");
    win.window().dispatch_event(slint::platform::WindowEvent::WindowActiveChanged(true));
    local::install_crash_report(if is_copy { "seat1" } else { "host" });
    let ctl = Ctl::new(&win, paths::find_env(), 492);
    let pads = SharedPads::new();
    pads.plug("pad1", "Test pad");
    pad::set_source(Box::new(pads.clone()));
    if is_copy {
        assert!(ctl.start_child(iq_sgwplay::local::child_role(7777)), "a copy");
    } else {
        let plan = r#"{"game":"bridgeiq","mode":"local","name":"Dana","seats":[
            {"index":0,"kind":"here","device":"keyboard","screen":0,"name":"Dana"},
            {"index":1,"kind":"here","device":"pad1","screen":1,"name":"Ben"},
            {"index":2,"kind":"ai"},
            {"index":3,"kind":"ai"}]}"#;
        ctl.apply_plan(&iq_sgwplay::seats::plan_from_text(plan).expect("a plan"));
    }
    let started = Instant::now();
    let me = Rc::new(RefCell::new(Person { acted_len: usize::MAX, acted_cards: usize::MAX, ..Default::default() }));
    let timer = Timer::default();
    let (w, c, p) = (win.as_weak(), ctl.clone(), me.clone());
    let ad = adapter.clone();
    let report = if is_copy { "copy.txt" } else { "host.txt" };
    timer.start(TimerMode::Repeated, Duration::from_millis(40), move || {
        let Some(win) = w.upgrade() else { return };
        let mut me = p.borrow_mut();
        let shot = |name: &str| {
            if let Some(d) = &shots {
                let _ = headless::render_png(&ad, size.0, size.1, &d.join(format!("couch_{mode}_{}_{name}.png", if is_copy { "copy" } else { "host" })));
            }
        };
        let press = |name: &str| {
            pads.press("pad1", name);
            c.pad_tick(Instant::now());
        };
        if started.elapsed() > Duration::from_secs(if is_copy { 840 } else { 800 }) {
            me.set("why", "timeout");
            put(&dir, report, &me.kv);
            let _ = slint::quit_event_loop();
            return;
        }
        if win.get_bl_open() {
            me.bl_seen = true;
        }
        let (phase, _, thinking) = c.info();
        let board = c.shared.lock().unwrap().game.as_ref().map(|g| g.board.board_number).unwrap_or(0);
        if me.done_at.is_some() && board != me.b1 && matches!(phase, Some(Phase::Bidding) | Some(Phase::Play)) && !me.board2 {
            me.board2 = true;
            me.set("board2", "true");
            me.set("b2", board.to_string());
            me.copy_wait = Some(Instant::now());
        }
        if me.board2 {
            if !me.reported {
                me.reported = true;
                let seen = me.bl_seen.to_string();
                me.set("bl_seen", seen);
                put(&dir, report, &me.kv);
            }
            if !is_copy && (dir.join("copy.txt").exists() || me.copy_wait.is_some_and(|t| t.elapsed() > Duration::from_secs(90))) {
                let _ = slint::quit_event_loop();
            }
            return;
        }
        if is_copy && win.get_bl_open() {
            me.bl_count += 1;
            match me.bl_count {
                1 => {
                    shot("blunder_box_pad");
                    me.set("bl_ptr0", win.global::<PadPtr>().get_ptr().to_string());
                    me.set("bl_keys", keys(&win));
                    let mut moves = vec![];
                    for k in ["right", "right", "left"] {
                        press(k);
                        moves.push(win.global::<PadPtr>().get_ptr().to_string());
                    }
                    me.set("bl_moves", moves.join(","));
                    let before = auction_len(&c);
                    press("b");
                    me.set("bl_b_closed", (!win.get_bl_open() && auction_len(&c) == before).to_string());
                }
                2 => {
                    press("a");
                    me.set("bl_a_hint", (!win.get_bl_open()).to_string());
                }
                _ => press("b"),
            }
            me.acted_len = usize::MAX;
            me.acted_cards = usize::MAX;
            return;
        }
        if is_copy && win.get_overlay_open() {
            press("a");
            return;
        }
        match phase {
            Some(Phase::Bidding) if !thinking && win.get_bidding_open() && win.get_can_pass() => {
                let len = auction_len(&c);
                if len == me.acted_len {
                    return;
                }
                if is_copy && me.direct < 2 {
                    me.direct += 1;
                    win.set_bl_title("Possible bidding blunder".into());
                    win.set_bl_text("opened by the test".into());
                    win.set_bl_sim(true);
                    win.set_bl_open(true);
                    c.show();
                    let d = me.direct.to_string();
                    me.set("bl_direct", d);
                    return;
                }
                me.acted_len = len;
                if is_copy {
                    press("x");
                    if !me.gate_noted {
                        me.gate_noted = true;
                        let (on, hint) = {
                            let s = c.shared.lock().unwrap();
                            (biq_ui::blunder::enabled(&s), s.note.hint.clone())
                        };
                        me.set("gate", format!("enabled={on} hint={hint:?} open={}", win.get_bl_open()));
                    }
                } else {
                    win.invoke_pass();
                }
            }
            Some(Phase::Play) if !thinking && win.get_can_next_card() => {
                if is_copy {
                    press("a");
                } else {
                    win.invoke_next_card();
                }
            }
            Some(Phase::Play) if !thinking && (win.get_play_south() || win.get_play_north()) => {
                let n = played(&c);
                if n == me.acted_cards {
                    return;
                }
                if me.claimed_at.is_some_and(|t| t.elapsed() < Duration::from_secs(4)) {
                    return;
                }
                if !is_copy && me.claims < 3 && n >= 24 && !me.kv.iter().any(|(k, _)| k == "claim") {
                    if me.claims > 0 {
                        let hint = c.shared.lock().unwrap().note.hint.clone();
                        let key = format!("claim_try{}", me.claims);
                        me.set(&key, hint);
                    }
                    me.claims += 1;
                    me.claimed_at = Some(Instant::now());
                    win.invoke_claim();
                    return;
                }
                me.acted_cards = n;
                if is_copy {
                    press("right");
                    press("a");
                } else {
                    let hand = if win.get_play_south() { win.get_south() } else { win.get_north() };
                    if let Some(card) = (0..hand.row_count()).filter_map(|i| hand.row_data(i)).find(|x| x.legal) {
                        win.invoke_card_clicked(card.code);
                    }
                }
            }
            Some(Phase::Done) => {
                if me.done_at.is_none() {
                    me.done_at = Some(Instant::now());
                    me.b1 = board;
                    me.set("done1", "true");
                    me.set("b1", board.to_string());
                    let (contract, hint) = {
                        let s = c.shared.lock().unwrap();
                        let g = s.game.as_ref().unwrap();
                        (g.contract.map(|k| format!("{}{} by {}", k.level, suit_to_char(k.suit), seat_to_char(k.declarer))).unwrap_or_else(|| "passed out".into()), s.note.hint.clone())
                    };
                    me.set("contract", contract);
                    me.set("claim", hint);
                }
                let (dd, full, log, vote_note, score_open) = {
                    let s = c.shared.lock().unwrap();
                    let dd = match &s.after.dd {
                        Some(Ok(_)) => "ok".to_string(),
                        Some(Err(e)) => format!("error: {e}"),
                        None => String::new(),
                    };
                    let full = s.game.as_ref().is_some_and(|g| g.original.iter().all(|h| h.len() == 13));
                    (dd, full, s.log_text.clone(), s.net.as_ref().map(|n| n.vote_note.clone()).unwrap_or_default(), s.score_open)
                };
                let dd_settled = !dd.is_empty();
                if dd_settled {
                    me.set("dd", dd.clone());
                    me.set("full", full.to_string());
                    me.set("log", log);
                }
                if is_copy {
                    let own = std::fs::read_dir(std::env::var("BIQ_LOG_DIR").unwrap_or_default()).map(|d| d.count()).unwrap_or(0);
                    me.set("own_log", own.to_string());
                }
                if !vote_note.is_empty() && me.vote_seen_at.is_none() {
                    me.vote_seen_at = Some(Instant::now());
                }
                let since = me.done_at.unwrap().elapsed();
                let settled = dd_settled || since > Duration::from_secs(60);
                if me.voted || !settled {
                    return;
                }
                let other_ready_3s = me.vote_seen_at.is_some_and(|t| t.elapsed() > Duration::from_secs(3));
                let first = since > Duration::from_secs(1);
                let mine_first = match mode.as_str() {
                    "host_first" => !is_copy,
                    _ => is_copy,
                };
                if !(if mine_first { first } else { other_ready_3s }) {
                    return;
                }
                me.voted = true;
                if is_copy {
                    if score_open && !me.sd_checked {
                        me.sd_checked = true;
                        shot("score_dialog_pad");
                        me.set("sd_ptr0", win.global::<PadPtr>().get_ptr().to_string());
                        me.set("sd_keys", keys(&win));
                        press("right");
                        me.set("sd_move", win.global::<PadPtr>().get_ptr().to_string());
                        press("left");
                    }
                    press("a");
                } else if mode == "host_button" {
                    win.invoke_new_deal();
                } else {
                    win.invoke_key("n".into(), true, false, false, false, false, false);
                }
                me.set("voted_at_ms", since.as_millis().to_string());
            }
            _ => {}
        }
    });
    slint::run_event_loop().expect("event loop");
    drop(timer);
    {
        let mut m = me.borrow_mut();
        if !m.reported {
            let seen = m.bl_seen.to_string();
            m.set("bl_seen", seen);
            m.set("why", "the window closed before board 2");
            put(&PathBuf::from(env("BIQ_CN_DIR")), report, &m.kv);
        }
    }
    ctl.shutdown();
    biq_core::game::exit_clean(0);
}

fn main() {
    biq_ui::testenv::isolate();
    if let Some(role) = iq_sgwplay::local::child_role(7777) {
        unsafe {
            if std::env::var_os("BIQ_CN_NOBL").is_none() {
                std::env::remove_var("BIQ_BLUNDER_CHECK");
                std::env::set_var("BIQ_BLUNDER_FORCE", "call");
                let cfg = PathBuf::from(env("BIQ_CN_DIR")).join("copycfg");
                let _ = std::fs::create_dir_all(cfg.join("sgw"));
                let _ = std::fs::write(cfg.join("sgw/bridge.toml"), "[teaching]\ncheck_user_actions = true\n");
                std::env::set_var("XDG_CONFIG_HOME", &cfg);
            }
        }
        local::isolate_child(&role);
        window_main(true);
        return;
    }
    if env("BIQ_CN_ROLE") == "host" {
        window_main(false);
        return;
    }
    parent();
}
