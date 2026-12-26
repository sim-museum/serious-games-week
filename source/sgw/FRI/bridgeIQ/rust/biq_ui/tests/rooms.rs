// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use biq_core::game::{Game, Phase};
use biq_core::models::*;
use biq_core::scoring::calculate_contract_score;
use biq_ui::rooms::{self, Rooms};
use biq_ui::{compare, headless, paths, Ctl, MainWindow};
use slint::platform::Key;
use slint::{ComponentHandle, Model, Timer, TimerMode};
use std::path::PathBuf;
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

fn key(k: Key) -> String {
    String::from(char::from(k))
}

fn expect_hand(original: &[Vec<Card>; 4], tricks: &[Trick], n: usize, seat: usize, suit: u8) -> String {
    let mut played: Vec<(usize, Card)> = vec![];
    for t in tricks {
        for (i, c) in t.cards.iter().enumerate() {
            played.push(((t.leader as usize + i) % 4, *c));
        }
    }
    let gone: Vec<Card> = played.iter().take(n).filter(|(s, _)| *s == seat).map(|(_, c)| *c).collect();
    let mut left: Vec<Card> = original[seat].iter().copied().filter(|c| c.suit == suit && !gone.contains(c)).collect();
    left.sort_by_key(|c| c.rank);
    let sym = ["\u{2660}", "\u{2665}", "\u{2666}", "\u{2663}"][suit as usize];
    let ranks: String = if left.is_empty() { "-".into() } else { left.iter().map(|c| if c.rank == 4 { "10".to_string() } else { rank_to_char(c.rank).to_string() }).collect() };
    format!("{sym} {ranks}")
}

fn expect_trick(tricks: &[Trick], n: usize) -> [String; 4] {
    let mut out: [String; 4] = Default::default();
    let (done, r) = (n / 4, n % 4);
    let shown = if r > 0 { tricks.get(done).map(|t| (t, r)) } else if n > 0 { tricks.get(done - 1).map(|t| (t, t.cards.len())) } else { None };
    if let Some((t, k)) = shown {
        for (i, c) in t.cards.iter().enumerate().take(k) {
            let sym = ["\u{2660}", "\u{2665}", "\u{2666}", "\u{2663}"][c.suit as usize];
            let rk = if c.rank == 4 { "10".to_string() } else { rank_to_char(c.rank).to_string() };
            out[(t.leader as usize + i) % 4] = format!("{sym}{rk}");
        }
    }
    out
}

fn room_ok(room: &biq_ui::CmpRoom, run: &rooms::BoardRun, n: usize) -> bool {
    let hands = &room.hands;
    for seat in 0..4 {
        for suit in 0..4u8 {
            let want = expect_hand(&run.hands, &run.tricks, n.min(run.tricks.iter().map(|t| t.cards.len()).sum()), seat, suit);
            if hands.row_data(seat * 4 + suit as usize).map(|l| l.text.to_string()) != Some(want) {
                return false;
            }
        }
    }
    let total: usize = run.tricks.iter().map(|t| t.cards.len()).sum();
    let want = expect_trick(&run.tricks, n.min(total));
    (0..4).all(|s| room.trick.row_data(s).map(|l| l.text.to_string()) == Some(want[s].clone()))
}

struct Lcg(u64);
impl Lcg {
    fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        self.0 >> 33
    }
}

fn random_score(r: &mut Lcg) -> i64 {
    let level = 1 + (r.next() % 7) as u8;
    let suit = (r.next() % 5) as u8;
    let doubled = r.next() % 4 == 0;
    let redoubled = doubled && r.next() % 4 == 0;
    let c = Contract { level, suit, doubled: doubled && !redoubled, redoubled, declarer: NORTH };
    let tricks = (r.next() % 14) as i32;
    let vul = r.next() % 2 == 0;
    let s = calculate_contract_score(&c, tricks, vul) as i64;
    if r.next() % 2 == 0 { s } else { -s }
}

fn main() {
    biq_ui::testenv::isolate();
    let size = (1400u32, 860u32);
    let out = std::env::var("BIQ_TEST_SHOTS").map(PathBuf::from).unwrap_or_else(|_| biq_ui::testenv::real_home().join("sgw/out/u7a_shots"));
    std::fs::create_dir_all(&out).unwrap();
    let tmp = std::env::temp_dir().join(format!("biq_rooms_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&tmp);
    std::fs::create_dir_all(&tmp).unwrap();
    unsafe {
        std::env::set_var("BIQ_TRICK_PAUSE_MS", "0");
        std::env::set_var("BIQ_LOG_DIR", tmp.join("log"));
        std::env::set_var("IQ_LLM_KEEP_WARM", "0");
        std::env::set_var("IQ_LLM_BASE_URL", biq_ui::fake_llm::DEAD_URL);
    }
    let first_board = std::env::var("BIQ_TEST_BOARD").ok().and_then(|v| v.parse::<i64>().ok()).unwrap_or(3);
    let mut fails: Vec<String> = vec![];
    let adapter = headless::install(size.0, size.1);
    let win = MainWindow::new().expect("window");
    win.show().expect("show");
    let ctl = Ctl::new(&win, paths::find_env(), first_board);
    let shot = |name: &str| {
        let p = out.join(name);
        match headless::render_png(&adapter, size.0, size.1, &p) {
            Ok(()) => println!("saved {}", p.display()),
            Err(e) => println!("shot {name} failed: {e}"),
        }
    };
    let env = ctl.shared.lock().unwrap().env.clone().expect("env");

    ctl.start();
    check(ctl.shared.lock().unwrap().rooms.stop.is_some() && ctl.shared.lock().unwrap().rooms.running, "a deal starts the closed room on a worker thread", &mut fails);
    check(!win.get_can_compare(), "the Compare chip is not live while the closed room plays", &mut fails);
    let mut boards: Vec<(i64, rooms::BoardRun, i64)> = vec![];
    let mut open_runs: Vec<rooms::BoardRun> = vec![];
    for round in 0..2 {
        win.invoke_autoplay();
        let c2 = ctl.clone();
        let ok = wait_until(Duration::from_secs(1500), move || {
            let s = c2.shared.lock().unwrap();
            s.game.as_ref().map(|g| g.phase == Phase::Done).unwrap_or(false) && s.rooms.closed.is_some() && s.after.steps.is_some()
        });
        check(ok, &format!("round {round}: the board finished and the closed room came in"), &mut fails);
        if !ok {
            break;
        }
        let (g, closed, can) = {
            let s = ctl.shared.lock().unwrap();
            (s.game.clone().unwrap(), s.rooms.closed.clone().unwrap(), s.can_compare())
        };
        let open = rooms::run_of_game(&g, "open", &ctl.shared.lock().unwrap().settings);
        check(can && win.get_can_compare(), "the Compare chip is live once both rooms are in", &mut fails);
        check(closed.board_number == g.board.board_number && closed.played, "the closed room belongs to this board and is played", &mut fails);
        check(closed.hands == g.original, "the closed room played the same deal", &mut fails);
        {
            let st = ctl.shared.lock().unwrap().settings.clone();
            let n = g.board.board_number;
            st.apply_process();
            let mut r = Game::new_board(&env, n).expect("the board");
            let _own = rooms::own_stream(&r.board);
            r.play_all_computer(&env, &st).expect("the closed room");
            let again = rooms::run_of_game(&r, "closed", &st);
            if again != closed {
                let first = closed.tricks.iter().zip(&again.tricks).position(|(x, y)| x != y);
                println!("  contract {:?} | {:?}; tricks {} | {}; first different trick {first:?}", closed.contract, again.contract, closed.declarer_tricks, again.declarer_tricks);
            }
            check(again == closed, &format!("board {n}: the closed room, played beside the open room, equals Game::play_all_computer with its own stream"), &mut fails);
        }
        let rooms_text = win.get_score_rooms().to_string();
        let swing = rooms::swing_ns(open.ns_score, closed.ns_score);
        println!("board {}: open N/S {:+}, closed N/S {:+}, swing {:+}", g.board.board_number, open.ns_score, closed.ns_score, swing);
        println!("score screen:\n{rooms_text}");
        check(rooms_text.contains("Open room") && rooms_text.contains("Closed room") && rooms_text.contains(&rooms::room_line(&closed)) && rooms_text.contains(&rooms::room_line(&open)), "the score screen shows both rooms", &mut fails);
        let want_swing = if swing == 0 { "0 IMP".to_string() } else { format!("{:+} IMP for you (N/S)", swing) };
        check(rooms_text.contains(&want_swing), &format!("the score screen shows the IMP swing ({want_swing})"), &mut fails);
        let tot = ctl.shared.lock().unwrap().rooms.totals();
        let want_tot = if tot.1 == 0 { "0 IMP".to_string() } else { format!("{:+} IMP for you (N/S)", tot.1) };
        check(tot.0 == round + 1 && rooms_text.contains(&format!("Session: {} board", tot.0)) && rooms_text.contains(&want_tot), &format!("the score screen shows the session total ({} boards, {})", tot.0, want_tot), &mut fails);
        let head = win.get_score_imp_head().to_string();
        let want_head = format!("{}: ", if swing == 0 { "0 IMPs".to_string() } else { format!("{:+} IMP{}", swing, if swing.abs() == 1 { "" } else { "s" }) });
        println!("headline: {head} | {} | sign {}", win.get_score_imp_sub(), win.get_score_imp_sign());
        check(head.starts_with(&want_head) && win.get_score_imp_sign() == swing.signum() && win.get_score_imp_sub().contains("You are N/S") && win.get_score_imp_sub().contains(&format!("{}", tot.0)), &format!("the score screen's IMP headline ({want_head}), its colour sign and the session line"), &mut fails);
        if round == 0 {
            shot("rust_score_rooms.png");
            std::fs::write(out.join("u7a_open.json"), open.to_value().to_string()).unwrap();
            std::fs::write(out.join("u7a_closed.json"), closed.to_value().to_string()).unwrap();
        }
        win.invoke_compare();
        check(win.get_cmp_open() && !win.get_score_open(), "Compare opens from the score screen's button", &mut fails);
        let max = compare::max_step(&open, &closed);
        let mut all_ok = true;
        for n in 0..=max {
            let (l, r) = (win.get_cmp_left(), win.get_cmp_right());
            if !(room_ok(&l, &open, n) && room_ok(&r, &closed, n)) {
                println!("  step {n}: a room's hands or trick are wrong");
                all_ok = false;
            }
            if n < max {
                headless::press(&win, &key(Key::RightArrow));
            }
        }
        check(all_ok, &format!("Compare: both rooms' hands and tricks are right at every one of the {max} steps (Right key)"), &mut fails);
        check(win.get_cmp_pos().contains(&format!("Card {max}/{max}")) && !win.get_cmp_can_next(), "Compare: the last card is the end", &mut fails);
        if round == 0 {
            shot("rust_compare_end.png");
        }
        headless::press(&win, &key(Key::Home));
        check(win.get_cmp_pos().contains(&format!("Card 0/{max}")), "Compare: Home goes to the start", &mut fails);
        headless::press(&win, &key(Key::DownArrow));
        check(win.get_cmp_pos().contains(&format!("Card 4/{max}")), "Compare: Down is a trick on", &mut fails);
        headless::press(&win, &key(Key::RightArrow));
        headless::press(&win, &key(Key::RightArrow));
        headless::press(&win, &key(Key::UpArrow));
        check(win.get_cmp_pos().contains(&format!("Card 5/{max}")), "Compare: Up is back to the start of the trick (PyQt's step rule)", &mut fails);
        headless::press(&win, &key(Key::UpArrow));
        check(win.get_cmp_pos().contains(&format!("Card 1/{max}")), "Compare: Up again is a trick earlier", &mut fails);
        headless::press(&win, &key(Key::PageDown));
        headless::press(&win, &key(Key::PageDown));
        headless::press(&win, &key(Key::RightArrow));
        if round == 0 {
            shot("rust_compare_mid.png");
        }
        headless::press(&win, &key(Key::End));
        check(win.get_cmp_pos().contains(&format!("Card {max}/{max}")), "Compare: End goes to the end", &mut fails);
        headless::press(&win, &key(Key::Escape));
        check(!win.get_cmp_open(), "Compare: Escape closes it", &mut fails);
        boards.push((g.board.board_number, closed, open.ns_score));
        open_runs.push(open);
        if round == 0 {
            ctl.new_deal();
        }
    }
    let _ = open_runs;

    let totals_two = ctl.shared.lock().unwrap().rooms.totals();
    let fixed = first_board + 40;
    let mut plays: Vec<String> = vec![];
    for on in [true, false, true] {
        {
            let mut s = ctl.shared.lock().unwrap();
            s.rooms.disabled = !on;
            s.board_no = fixed - 1;
        }
        biq_core::play::declarer_search::seed_global(4242);
        ctl.new_deal();
        win.invoke_autoplay();
        let c2 = ctl.clone();
        let ok = wait_until(Duration::from_secs(1500), move || c2.shared.lock().unwrap().game.as_ref().map(|g| g.phase == Phase::Done).unwrap_or(false));
        check(ok, &format!("fixed board {fixed}, closed room {}: the open room finished", if on { "on" } else { "off" }), &mut fails);
        let p: String = ctl.shared.lock().unwrap().game.as_ref().map(|g| g.board.tricks.iter().flat_map(|t| t.cards.iter().map(|c| c.to_str())).collect::<Vec<_>>().join(" ")).unwrap_or_default();
        plays.push(p);
    }
    check(!plays[0].is_empty() && plays[0] == plays[1] && plays[1] == plays[2], "the open room's 52 cards are identical with the closed room on, off and on again", &mut fails);
    ctl.shared.lock().unwrap().rooms.disabled = false;

    ctl.new_deal();
    let stop = ctl.shared.lock().unwrap().rooms.stop.clone();
    check(stop.is_some() && ctl.shared.lock().unwrap().rooms.running, "the next deal starts a closed room", &mut fails);
    ctl.new_deal();
    check(stop.map(|s| s.load(std::sync::atomic::Ordering::SeqCst)).unwrap_or(false), "a New deal stops the closed room that was still playing", &mut fails);
    check(ctl.shared.lock().unwrap().rooms.closed.is_none() && !win.get_can_compare(), "and its result is gone", &mut fails);

    let mut r = Lcg(7);
    let mut pairs: Vec<(i64, i64)> = boards.iter().map(|(_, c, o)| (*o, c.ns_score)).collect();
    while pairs.len() < 305 {
        pairs.push((random_score(&mut r), random_score(&mut r)));
    }
    let inp = tmp.join("pairs.json");
    let outp = tmp.join("py.json");
    std::fs::write(&inp, serde_json::json!({"pairs": pairs, "match_size": 5}).to_string()).unwrap();
    let py = std::env::var("BIQ_PYTHON").unwrap_or_else(|_| "/home/user/sgw/FRI/bridgeIQ/venv/bin/python".into());
    let script = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../tools/imp_diff.py");
    let st = std::process::Command::new(&py).arg("-I").arg(&script).arg(&inp).arg(&outp).status();
    check(matches!(&st, Ok(s) if s.success()), "the Python oracle ran (tools/imp_diff.py, the venv python)", &mut fails);
    if let Ok(text) = std::fs::read_to_string(&outp) {
        let v: serde_json::Value = serde_json::from_str(&text).unwrap();
        let sw: Vec<i64> = v["swings"].as_array().unwrap().iter().map(|x| x.as_i64().unwrap()).collect();
        let tt: Vec<i64> = v["totals"].as_array().unwrap().iter().map(|x| x.as_i64().unwrap()).collect();
        let bad_sw = pairs.iter().zip(&sw).filter(|((o, c), p)| rooms::swing_ns(*o, *c) as i64 != **p).count();
        check(sw.len() == pairs.len() && bad_sw == 0, &format!("the IMP swing equals Python's get_imp_swing on {} score pairs ({} differ)", pairs.len(), bad_sw), &mut fails);
        let mut bad_tot = 0;
        for (i, chunk) in pairs.chunks(5).enumerate() {
            let mut rm = Rooms::default();
            for (j, (o, c)) in chunk.iter().enumerate() {
                rm.session.insert(j as i64 + 1, (*o, *c));
            }
            if rm.totals().1 as i64 != tt[i] {
                bad_tot += 1;
            }
        }
        check(tt.len() == pairs.len().div_ceil(5) && bad_tot == 0, &format!("the match total equals Python's get_total_imps (ns - ew) on {} matches of 5 boards ({} differ)", tt.len(), bad_tot), &mut fails);
        let (cnt, imps) = totals_two;
        check(cnt == boards.len(), "the window counted both boards of this run", &mut fails);
        let two: i64 = sw.iter().take(boards.len()).sum();
        check(imps as i64 == two, &format!("the window's session total ({imps}) is the sum of Python's swings for the two boards ({two})"), &mut fails);
    }
    println!("{}", if fails.is_empty() { "ROOMS TEST PASSED".to_string() } else { format!("ROOMS TEST FAILED: {fails:?}") });
    biq_core::game::exit_clean(if fails.is_empty() { 0 } else { 1 });
}
