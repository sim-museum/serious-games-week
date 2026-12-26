// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use biq_core::game::{bid_to_str, Phase};
use biq_core::models::*;
use biq_ui::{headless, paths, together, Ctl, MainWindow};
use slint::{ComponentHandle, Model, Timer, TimerMode};
use std::cell::RefCell;
use std::path::{Path, PathBuf};
use std::process::{Child, Command};
use std::rc::Rc;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

fn check(ok: bool, what: &str, fails: &mut Vec<String>) {
    println!("{} {}", if ok { "ok  " } else { "FAIL" }, what);
    if !ok {
        fails.push(what.to_string());
    }
}

fn now_ms() -> u128 {
    SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_millis()).unwrap_or(0)
}

fn env(k: &str) -> String {
    std::env::var(k).unwrap_or_default()
}

fn free_port() -> u16 {
    let l = std::net::TcpListener::bind("127.0.0.1:0").expect("a free port");
    l.local_addr().unwrap().port()
}

fn claim_board(mode: &str) -> i64 {
    std::env::var("BIQ_NETWIN_BOARD").ok().and_then(|v| v.parse::<i64>().ok()).unwrap_or(if mode == "claim_guest" { 3 } else { 28 })
}

fn spawn(role: &str, mode: &str, dir: &Path, port: u16, shots: &Option<PathBuf>) -> Child {
    let mut c = Command::new(std::env::current_exe().unwrap());
    c.env("BIQ_NETWIN_ROLE", role)
        .env("BIQ_NETWIN_MODE", mode)
        .env("BIQ_NETWIN_DIR", dir)
        .env("BIQ_NETWIN_PORT", port.to_string())
        .env("BIQ_LOG_DIR", dir.join(format!("log_{role}")))
        .env("IQ_LLM_BASE_URL", "http://127.0.0.1:9/v1")
        .env("IQ_LLM_KEEP_WARM", "0")
        .env("SGW_CHILD", "1")
        .env("BIQ_TRICK_PAUSE_MS", if role == "host" && mode != "multi" { "250" } else { "0" })
        .env_remove("SGW_PLAN")
        .env_remove("SGW_LOBBY");
    if mode == "vanish" {
        c.env("BIQ_RETRY_SECONDS", "0").env("BIQ_RETRY_MS", "500");
    }
    if mode.starts_with("claim") {
        c.env("BIQ_NETWIN_BOARD", claim_board(mode).to_string());
    }
    if let Some(s) = shots {
        c.env("BIQ_TEST_SHOTS", s);
    }
    c.spawn().expect("spawn a child")
}

fn wait_for(child: &mut Child, limit: Duration) -> Option<i32> {
    let t0 = Instant::now();
    loop {
        if let Ok(Some(st)) = child.try_wait() {
            return st.code();
        }
        if t0.elapsed() > limit {
            let _ = child.kill();
            let _ = child.wait();
            return None;
        }
        std::thread::sleep(Duration::from_millis(100));
    }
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

fn parent() {
    let mut fails = vec![];
    let shots = std::env::var("BIQ_TEST_SHOTS").ok().map(PathBuf::from);
    let base = std::env::temp_dir().join(format!("biq_netwin_{}", std::process::id()));

    let boards: i64 = std::env::var("BIQ_NETWIN_BOARDS").ok().and_then(|v| v.parse().ok()).unwrap_or(1);
    let only = std::env::var("BIQ_NETWIN_ONLY").unwrap_or_else(|_| if boards > 1 { "m".into() } else { String::new() });
    let want = |t: &str| only.is_empty() || only.contains(t);
    if boards > 1 && want("m") {
        let dir = base.join("m");
        std::fs::create_dir_all(&dir).unwrap();
        let port = free_port();
        let mut host = spawn("host", "multi", &dir, port, &shots);
        std::thread::sleep(Duration::from_millis(1500));
        let mut guest = spawn("guest", "multi", &dir, port, &shots);
        let t0 = Instant::now();
        let gc = wait_for(&mut guest, Duration::from_secs(400 + 25 * boards as u64));
        let hc = wait_for(&mut host, Duration::from_secs(60));
        let total = t0.elapsed().as_secs_f64();
        check(hc == Some(0), &format!("(M) the host window ended cleanly ({hc:?})"), &mut fails);
        check(gc == Some(0), &format!("(M) the guest window ended cleanly ({gc:?})"), &mut fails);
        let (h, g) = (read_kv(&dir.join("host.txt")), read_kv(&dir.join("guest.txt")));
        let (mut agree, mut secs) = (0, vec![]);
        let b0: i64 = std::env::var("BIQ_NETWIN_BOARD").ok().and_then(|v| v.parse().ok()).unwrap_or(11);
        for k in 0..boards {
            let key = format!("b{}", b0 + k);
            let (hv, gv) = (h.get(&key), g.get(&key));
            let same = hv.is_some() && hv == gv && hv.is_some_and(|v| !v.starts_with(" /"));
            if same {
                agree += 1;
            } else {
                println!("   board {} differs or is missing: host {:?} guest {:?}", b0 + k, hv, gv);
            }
            if let Some(s) = g.get(&format!("secs{}", b0 + k)).and_then(|s| s.parse::<f64>().ok()) {
                secs.push(s);
            }
        }
        check(agree == boards, &format!("(M) both windows show the same auction, cards and result on every one of {boards} boards (agree on {agree})"), &mut fails);
        check(g.get("masked") == Some(&"true".to_string()), "(M) the guest window only ever held its own hand and dummy's", &mut fails);
        if let Ok(f) = std::env::var("BIQ_NETWIN_FILE") {
            let deals = biq_ui::dealfile::read_file(Path::new(&f)).unwrap_or_default();
            let mut same = 0;
            for k in 0..boards {
                let Some(d) = deals.get(k as usize) else { continue };
                let hands: [Vec<Card>; 4] = [0, 1, 2, 3].map(|s| d.board.hands[s].as_ref().map(|h| h.cards.clone()).unwrap_or_default());
                let want = format!("{}|{}|{}", biq_core::pavlicek::deal_id(&hands), seat_to_char(d.board.dealer), d.board.vul().value());
                let key = format!("deal{}", b0 + k);
                if h.get(&key) == Some(&want) && g.get(&key) == Some(&want) {
                    same += 1;
                } else {
                    println!("   deal {} of the file: want {want}, host {:?}, guest {:?}", k + 1, h.get(&key), g.get(&key));
                }
            }
            check(same == boards, &format!("(M) the host's deal file reached the guest: both windows played the file's first {boards} deals (hands, dealer, vulnerability): {same}"), &mut fails);
        }
        let mean = if secs.is_empty() { 0.0 } else { secs.iter().sum::<f64>() / secs.len() as f64 };
        println!("   {boards} boards in {total:.0} s; seconds per board at the guest window: mean {mean:.2}, max {:.2}", secs.iter().cloned().fold(0.0, f64::max));
    }
    if want("e") {
        let dir = base.join("e");
        std::fs::create_dir_all(&dir).unwrap();
        let env = paths::find_env().expect("the data");
        let mut bdl = String::from("BridgeIQ log header\n************************************************************\n");
        for (k, (dealer, vul, c, made)) in [
            (SOUTH, Vulnerability::None, Contract { level: 4, suit: SPADES, doubled: false, redoubled: false, declarer: SOUTH }, 10),
            (WEST, Vulnerability::Both, Contract { level: 3, suit: NOTRUMP, doubled: false, redoubled: false, declarer: EAST }, 9),
        ]
        .into_iter()
        .enumerate()
        {
            let g = biq_core::game::Game::new_board(&env, 60 + k as i64).unwrap();
            let mut b = g.board.clone();
            b.dealer = dealer;
            b.vulnerability = Some(vul);
            b.contract = Some(c);
            b.declarer_tricks = made;
            bdl += &biq_core::board_log::bdl_entry(&b, &g.original).unwrap();
        }
        let file = dir.join("two.bdl");
        std::fs::write(&file, &bdl).unwrap();
        unsafe { std::env::set_var("BIQ_NETWIN_FILE", &file); }
        unsafe { std::env::set_var("BIQ_NETWIN_BOARD", "1"); }
        unsafe { std::env::set_var("BIQ_NETWIN_BOARDS", "2"); }
        unsafe { std::env::set_var("BIQ_NETWIN_END", "1"); }
        unsafe { std::env::set_var("BIQ_GUEST_END_MS", "1500"); }
        let port = free_port();
        let mut host = spawn("host", "multi", &dir, port, &shots);
        std::thread::sleep(Duration::from_millis(1500));
        let mut guest = spawn("guest", "multi", &dir, port, &shots);
        let gc = wait_for(&mut guest, Duration::from_secs(500));
        let hc = wait_for(&mut host, Duration::from_secs(80));
        check(hc == Some(0), &format!("(E) the host window ended cleanly ({hc:?})"), &mut fails);
        check(gc == Some(0), &format!("(E) the guest window ended cleanly ({gc:?})"), &mut fails);
        let (h, g) = (read_kv(&dir.join("host.txt")), read_kv(&dir.join("guest.txt")));
        for k in ["b1", "b2"] {
            let calls = |m: &std::collections::BTreeMap<String, String>| m.get(k).map(|v| v.split(" / ").next().unwrap_or("").split(' ').filter(|x| !x.is_empty()).count()).unwrap_or(0);
            check(calls(&h) >= 4 && calls(&g) >= 4 && h.get(k) == g.get(k), &format!("(E) board {k}: the auction was played at the LAN table, not skipped to the file's contract (host {} calls, guest {}); both windows agree", calls(&h), calls(&g)), &mut fails);
        }
        let (ht, gt) = (h.get("end_title").cloned().unwrap_or_default(), g.get("end_title").cloned().unwrap_or_default());
        println!("   host panel: {ht}\n   guest panel: {gt}\n   guest text: {}", g.get("end_text").cloned().unwrap_or_default());
        check(ht.starts_with("Deal file match complete: 2 boards of 2"), "(E) the host's match ended with its end panel", &mut fails);
        check(gt.starts_with("Match complete: 2 boards"), "(E) the guest got the end panel too (built from the boards it was given: nothing added to the protocol)", &mut fails);
        check(g.get("end_text").is_some_and(|t| t.contains("Board 1") && t.contains("Board 2")) && h.get("end_text").is_some_and(|t| t.contains("Board 1") && t.contains("Board 2")), "(E) the guest's panel lists the same two boards", &mut fails);
        unsafe { std::env::remove_var("BIQ_NETWIN_END"); }
        unsafe { std::env::remove_var("BIQ_NETWIN_FILE"); }
        unsafe { std::env::remove_var("BIQ_NETWIN_BOARDS"); }
        unsafe { std::env::remove_var("BIQ_NETWIN_BOARD"); }
    }
    if want("a") {
        let dir = base.join("a");
        std::fs::create_dir_all(&dir).unwrap();
        let port = free_port();
        let mut host = spawn("host", "full", &dir, port, &shots);
        std::thread::sleep(Duration::from_millis(1500));
        let mut guest = spawn("guest", "full", &dir, port, &shots);
        let gc = wait_for(&mut guest, Duration::from_secs(420));
        let hc = wait_for(&mut host, Duration::from_secs(60));
        check(hc == Some(0), &format!("(A) the host window ended cleanly ({hc:?})"), &mut fails);
        check(gc == Some(0), &format!("(A) the guest window ended cleanly ({gc:?})"), &mut fails);
        let (h, g) = (read_kv(&dir.join("host.txt")), read_kv(&dir.join("guest.txt")));
        for k in ["auction", "plays", "outcome"] {
            println!("   host {k}: {}", h.get(k).cloned().unwrap_or_default());
        }
        check(h.get("auction").is_some_and(|a| !a.is_empty()), "(A) the host window played an auction", &mut fails);
        check(h.get("auction") == g.get("auction"), "(A) both windows show the same auction", &mut fails);
        check(h.get("plays") == g.get("plays") && h.get("plays").is_some_and(|p| p.split(' ').count() >= 20), "(A) both windows show the same cards, in the same order", &mut fails);
        check(h.get("outcome") == g.get("outcome") && h.get("outcome").is_some_and(|o| !o.is_empty()), &format!("(A) both windows show the same result ({})", h.get("outcome").cloned().unwrap_or_default()), &mut fails);
        check(h.get("title") == g.get("title") && h.get("title").is_some_and(|t| t.contains(" by ") || t.contains("Passed")), &format!("(A) both score screens read alike ({})", g.get("title").cloned().unwrap_or_default()), &mut fails);
        println!("   host closed: {} | guest closed: {}", h.get("closed_line").cloned().unwrap_or_default(), g.get("closed_line").cloned().unwrap_or_default());
        println!("   guest score screen: {}", g.get("rooms_text").cloned().unwrap_or_default());
        check(g.get("closed_line").is_some_and(|l| !l.is_empty()) && h.get("closed_line") == g.get("closed_line"), "(A) the guest got the host's closed-room result (same contract, tricks and score)", &mut fails);
        check(g.get("closed_board") == h.get("closed_board") && g.get("can_compare") == Some(&"true".to_string()) && h.get("can_compare") == Some(&"true".to_string()), "(A) the closed room is the board's, and both windows can Compare", &mut fails);
        check(h.get("rooms_text") == g.get("rooms_text") && g.get("rooms_text").is_some_and(|t| t.contains("Closed room (computer") && t.contains("IMP")), "(A) both score screens show the same two rooms and IMP swing", &mut fails);
        println!("   host scores: {} | guest scores: {}", h.get("scores_cells").cloned().unwrap_or_default(), g.get("scores_cells").cloned().unwrap_or_default());
        check(g.get("scores_cells").is_some_and(|c| !c.is_empty() && !c.contains(" / ")) && h.get("scores_cells") == g.get("scores_cells"), "(A) the guest's Scores panel shows the same line as the host's: both rooms of the board", &mut fails);
        check(h.get("scores_summary") == g.get("scores_summary") && g.get("scores_summary").is_some_and(|t| t.contains("Boards: 1")), "(A) the same summary line (boards, running IMPs) on both", &mut fails);
        check(h.get("scores_qss") == g.get("scores_qss") && g.get("scores_qss").is_some_and(|q| q.contains("board.2.number") && q.contains("board.1.contract")), "(A) the same score sheet (.qss, but for the system names each window's settings give) on both", &mut fails);
        check(g.get("compare_open") == Some(&"true".to_string()) && g.get("compare_closed") == Some(&"true".to_string()) && g.get("compare_pos").is_some_and(|p| p.starts_with("Card ") && !p.starts_with("Card 0/")), "(A) the guest opened Compare, stepped to the end and closed it", &mut fails);
        check(h.get("board2") == Some(&"12".to_string()) && g.get("board2") == Some(&"12".to_string()), "(A) the next-board vote dealt board 2 (12) on both windows", &mut fails);
        check(g.get("masked") == Some(&"true".to_string()), "(A) the guest window only ever held its own hand and dummy's", &mut fails);
        check(g.get("seat") == Some(&"N".to_string()), "(A) the guest sat at North on the seat board", &mut fails);
        println!("   the joiner found the host through: {}", g.get("found_by").cloned().unwrap_or_default());
        check(g.get("found_by").is_some_and(|f| f == "beacon" || f == "address"), "(A) the joiner reached the host (beacon or address)", &mut fails);
        check(g.get("bottom_turn").is_some_and(|t| t.starts_with("true")), &format!("(A) the guest's own seat label says it is its turn ({})", g.get("bottom_turn").cloned().unwrap_or_default()), &mut fails);
        check(h.get("bottom_turn").is_some_and(|t| t.starts_with("true")), &format!("(A) the host's own seat label says it is its turn ({})", h.get("bottom_turn").cloned().unwrap_or_default()), &mut fails);
        check(h.get("others_turn").is_some_and(|t| t.starts_with("true")), &format!("(A) the host sees whose turn it is when it is not its own ({})", h.get("others_turn").cloned().unwrap_or_default()), &mut fails);
        check(g.get("others_turn").is_some_and(|t| t.starts_with("true")), &format!("(A) the guest sees whose turn it is when it is not its own ({})", g.get("others_turn").cloned().unwrap_or_default()), &mut fails);
        check(g.get("names").is_some_and(|n| n.contains("Dana") && n.contains("Computer")) && h.get("names").is_some_and(|n| n.contains("Gus") && n.contains("Computer")), &format!("(A) each seat's label says who plays it (guest: {} / host: {})", g.get("names").cloned().unwrap_or_default(), h.get("names").cloned().unwrap_or_default()), &mut fails);
        check(h.get("room_seen") == Some(&"true".to_string()) && h.get("room_guest_listed") == Some(&"true".to_string()), "(A) the host's waiting room listed the guest at North, with the addresses", &mut fails);
        check(g.get("clears").and_then(|c| c.parse::<u32>().ok()).is_some_and(|c| c >= 1), &format!("(A) the guest received the host's trick_clear ({} times)", g.get("clears").cloned().unwrap_or_default()), &mut fails);
        check(g.get("closed_offered") == Some(&"false".to_string()), "(A) the seats the lobby gave the computer were not offered to the guest", &mut fails);
    }

    if want("a") {
        let (h, g) = (read_kv(&base.join("a").join("host.txt")), read_kv(&base.join("a").join("guest.txt")));
        let has = |m: &std::collections::BTreeMap<String, String>, k: &str, v: &str| m.get(k).is_some_and(|t| t.split(' ').any(|w| w == v));
        for (who, m) in [("host", &h), ("guest", &g)] {
            println!("   {who} mid-play buttons: {}", m.get("mid_buttons").cloned().unwrap_or_default());
            println!("   {who} mid-play geometry: {}", m.get("mid_geom").cloned().unwrap_or_default());
            println!("   {who} board-over buttons: {}", m.get("done_buttons").cloned().unwrap_or_default());
            for (k, v) in [("ready", "false"), ("undo", "false"), ("autoplay", "false"), ("review", "false"), ("evaluate", "true"), ("next_card", "false")] {
                check(has(m, "mid_buttons", &format!("{k}={v}")), &format!("(A) {who} mid-play: {k} = {v}"), &mut fails);
            }
            for (k, v) in [("ready", "true"), ("review", "true"), ("undo", "false"), ("autoplay", "false"), ("evaluate", "true"), ("next_card", "false")] {
                check(has(m, "done_buttons", &format!("{k}={v}")), &format!("(A) {who} after the board: {k} = {v}"), &mut fails);
            }
            check(m.get("mid_geom").is_some_and(|t| t.contains("ok=true")), &format!("(A) {who}: a side dummy lies inside the window mid-play ({})", m.get("mid_geom").cloned().unwrap_or_default()), &mut fails);
        }
        check(has(&h, "mid_buttons", "hint=true") && has(&h, "mid_buttons", "claim=true"), "(A) the host on its own turn mid-play: Hint and Claim enabled", &mut fails);
        check(h.get("room_ready").is_some_and(|t| t.contains("ready=false")), &format!("(A) the host's waiting room: Ready for next board is off ({})", h.get("room_ready").cloned().unwrap_or_default()), &mut fails);
        let hint = g.get("hint_note").cloned().unwrap_or_default();
        check(hint.starts_with("Hint: play") || hint.starts_with("Hint: bid"), &format!("(A) the guest's Hint on its own turn answered ({hint})"), &mut fails);
    }

    for (tag, mode) in [("c", "claim_host"), ("d", "claim_guest")] {
        if !want(tag) {
            continue;
        }
        let dir = base.join(tag);
        std::fs::create_dir_all(&dir).unwrap();
        let port = free_port();
        let mut host = spawn("host", mode, &dir, port, &None);
        std::thread::sleep(Duration::from_millis(1500));
        let mut guest = spawn("guest", mode, &dir, port, &None);
        let gc = wait_for(&mut guest, Duration::from_secs(420));
        let hc = wait_for(&mut host, Duration::from_secs(60));
        check(hc == Some(0) && gc == Some(0), &format!("({}) both windows ended cleanly (host {hc:?}, guest {gc:?})", tag.to_uppercase()), &mut fails);
        let (h, g) = (read_kv(&dir.join("host.txt")), read_kv(&dir.join("guest.txt")));
        let tp = |m: &std::collections::BTreeMap<String, String>| m.get("tricks_played").and_then(|t| t.parse::<usize>().ok()).unwrap_or(99);
        println!("   {mode}: host outcome {} after {} tricks; guest outcome {} after {} tricks", h.get("outcome").cloned().unwrap_or_default(), tp(&h), g.get("outcome").cloned().unwrap_or_default(), tp(&g));
        check(tp(&h) < 13 && tp(&g) < 13, &format!("({}) the board ended by an accepted claim, before the 13th trick (host {} tricks played, guest {})", tag.to_uppercase(), tp(&h), tp(&g)), &mut fails);
        check(h.get("outcome") == g.get("outcome") && h.get("outcome").is_some_and(|o| !o.is_empty()), &format!("({}) both windows show the same claimed result and score ({})", tag.to_uppercase(), h.get("outcome").cloned().unwrap_or_default()), &mut fails);
        check(h.get("title") == g.get("title"), &format!("({}) both score screens read alike", tag.to_uppercase()), &mut fails);
        let b2 = (claim_board(mode) + 1).to_string();
        check(h.get("board2") == Some(&b2) && g.get("board2") == Some(&b2), &format!("({}) the vote after the claim dealt board {b2} on both", tag.to_uppercase()), &mut fails);
    }

    if want("b") {
        let dir = base.join("b");
        std::fs::create_dir_all(&dir).unwrap();
        let port = free_port();
        let mut host = spawn("host", "vanish", &dir, port, &None);
        std::thread::sleep(Duration::from_millis(1500));
        let mut guest = spawn("guest", "vanish", &dir, port, &None);
        let t0 = Instant::now();
        while !dir.join("host_holding").exists() && t0.elapsed() < Duration::from_secs(300) {
            std::thread::sleep(Duration::from_millis(100));
        }
        check(dir.join("host_holding").exists(), "(B) the board is mid-play when the host goes", &mut fails);
        std::thread::sleep(Duration::from_millis(700));
        let killed = now_ms();
        let _ = host.kill();
        let _ = host.wait();
        let gc = wait_for(&mut guest, Duration::from_secs(60));
        check(gc == Some(0), &format!("(B) the guest window did not hang and ended cleanly ({gc:?})"), &mut fails);
        let g = read_kv(&dir.join("guest.txt"));
        let lost: Option<u128> = g.get("lost_ms").and_then(|v| v.parse().ok());
        let after = lost.map(|l| l.saturating_sub(killed));
        println!("   the guest showed the message {} ms after the host process was killed", after.map(|a| a.to_string()).unwrap_or("never".into()));
        check(after.is_some_and(|a| a < 5000), "(B) the guest showed its message within 5 seconds of the host's vanishing", &mut fails);
        let text = g.get("overlay").cloned().unwrap_or_default();
        check(g.get("overlay_title").map(String::as_str) == Some("Dana has left the table") && text.contains("cannot be finished") && text.contains("Continue with computer players") && text.contains("Quit to the menu"), &format!("(B) the message is plain: {} / {text}", g.get("overlay_title").cloned().unwrap_or_default()), &mut fails);
        check(g.get("status").is_some_and(|s| s.contains("Dana has left")), &format!("(B) the status line says so too ({})", g.get("status").cloned().unwrap_or_default()), &mut fails);
        let (b0, b1) = (g.get("board_before").cloned().unwrap_or_default(), g.get("board_after").cloned().unwrap_or_default());
        check(!b1.is_empty() && b1 != b0, &format!("(B) Continue: the guest runs the table and a new board is dealt (board {b0} -> {b1}; status {})", g.get("status_after").cloned().unwrap_or_default()), &mut fails);
    }
    let _ = std::fs::remove_dir_all(&base);
    println!("{}", if fails.is_empty() { "NET WINDOW TEST PASSED" } else { "NET WINDOW TEST FAILED" });
    biq_core::game::exit_clean(if fails.is_empty() { 0 } else { 1 });
}

#[derive(Default)]
struct St {
    stage: u32,
    t0: Option<Instant>,
    bid_made: bool,
    held_until: Option<Instant>,
    marker_written: bool,
    shot_mid: bool,
    done: bool,
    voted: bool,
    kv: Vec<(String, String)>,
    found_by: String,
    others_turn: String,
    bottom_turn: String,
    masked: bool,
    names: String,
    room_seen: bool,
    room_guest_listed: bool,
    closed_offered: bool,
    claim_tried: bool,
    claim_tries: u32,
    hint_tried: bool,
    room_ready: String,
    waiting_since: Option<Instant>,
    done_wait: Option<Instant>,
    closing: Option<Instant>,
    last_board: i64,
    board_since: Option<Instant>,
    end_voted: bool,
}

fn put(dir: &Path, name: &str, kv: &[(String, String)]) {
    let text: String = kv.iter().map(|(k, v)| format!("{k}={v}\n")).collect();
    let _ = std::fs::write(dir.join(name), text);
}

fn buttons(win: &MainWindow) -> String {
    format!(
        "ready={} next_card={} hint={} undo={} claim={} evaluate={} autoplay={} review={}",
        win.get_next_deal_enabled(),
        win.get_can_next_card(),
        win.get_can_hint(),
        win.get_can_undo(),
        win.get_can_claim(),
        win.get_can_evaluate(),
        win.get_autoplay_enabled(),
        win.get_can_review()
    )
}

fn geometry(win: &MainWindow) -> String {
    let sz = win.window().size();
    let w = sz.width as f32;
    let mut sides = 0;
    let mut ok = true;
    for (hx, hw) in [(win.get_west_hand_x(), win.get_west_hand_w()), (win.get_east_hand_x(), win.get_east_hand_w())] {
        if hw > 0.0 {
            sides += 1;
            ok &= hx >= 0.0 && hx + hw <= w;
        }
    }
    format!("sides={sides} ok={ok} west={:.0}..{:.0} east={:.0}..{:.0} of {w}", win.get_west_hand_x(), win.get_west_hand_x() + win.get_west_hand_w(), win.get_east_hand_x(), win.get_east_hand_x() + win.get_east_hand_w())
}

fn played_count(ctl: &Ctl) -> usize {
    let s = ctl.shared.lock().unwrap();
    s.game.as_ref().map(|g| g.board.tricks.len() * 4 + g.board.current_trick.as_ref().map(|t| t.cards.len()).unwrap_or(0)).unwrap_or(0)
}

fn child(role: &str) {
    let mode = env("BIQ_NETWIN_MODE");
    let dir = PathBuf::from(env("BIQ_NETWIN_DIR"));
    let port: u16 = env("BIQ_NETWIN_PORT").parse().unwrap();
    let shots = std::env::var("BIQ_TEST_SHOTS").ok().map(PathBuf::from);
    let size = (1060u32, 720u32);
    let adapter = headless::install(size.0, size.1);
    let win = MainWindow::new().expect("window");
    win.show().expect("show");
    let envr = paths::find_env();
    let first_board: i64 = env("BIQ_NETWIN_BOARD").parse().unwrap_or(11);
    let ctl = Ctl::new(&win, envr, first_board);
    let shot = {
        let adapter = adapter.clone();
        let shots = shots.clone();
        let tag = role.to_string();
        move |name: &str| {
            if let Some(d) = &shots {
                let _ = headless::render_png(&adapter, size.0, size.1, &d.join(format!("u6b_{tag}_{name}.png")));
            }
        }
    };
    let st = Rc::new(RefCell::new(St { masked: true, ..Default::default() }));
    st.borrow_mut().t0 = Some(Instant::now());
    use slint::platform::WindowEvent;
    win.window().dispatch_event(WindowEvent::WindowActiveChanged(true));

    if role == "host" {
        if let Ok(f) = std::env::var("BIQ_NETWIN_FILE") {
            let c = biq_ui::matchctl::Choices { source: biq_ui::matchctl::Source::DealFile, file: f, ..Default::default() };
            ctl.match_prepare(c).expect("the host's match");
        }
    }
    if role == "host" {
        let plan = format!(
            r#"{{"game":"bridgeiq","mode":"host","port":{port},"name":"Dana","seats":[{{"index":0,"kind":"net"}},{{"index":1,"kind":"ai"}},{{"index":2,"kind":"here","device":"keyboard","screen":0}},{{"index":3,"kind":"ai"}}]}}"#
        );
        let plan = iq_sgwplay::seats::plan_from_text(&plan).expect("a plan");
        ctl.apply_plan(&plan);
    } else {
        ctl.open_lobby(Some("join"));
        ctl.lobby_without_setup();
    }

    let timer = Timer::default();
    let (w, ctl2, st2) = (win.as_weak(), ctl.clone(), st.clone());
    let role = role.to_string();
    let dir2 = dir.clone();
    timer.start(TimerMode::Repeated, Duration::from_millis(30), move || {
        let Some(win) = w.upgrade() else { return };
        let mut st = st2.borrow_mut();
        let elapsed = st.t0.unwrap().elapsed();
        let finish = |st: &St, win: &MainWindow, ok: bool| {
            let mut kv = st.kv.clone();
            kv.push(("ok".into(), ok.to_string()));
            put(&dir2, &format!("{role}.txt"), &kv);
            let _ = win;
            let _ = slint::quit_event_loop();
        };
        if elapsed > Duration::from_secs(380 + 25 * std::env::var("BIQ_NETWIN_BOARDS").ok().and_then(|v| v.parse::<u64>().ok()).unwrap_or(1)) {
            finish(&st, &win, false);
            return;
        }
        let label = |win: &MainWindow, pos: usize| -> String { [win.get_north_label(), win.get_east_label(), win.get_south_label(), win.get_west_label()][pos].to_string() };

        if role == "guest" && st.stage == 0 {
            let v = win.get_lobby();
            let found: Vec<String> = v.found.iter().map(|s| s.to_string()).collect();
            let mine = found.iter().position(|l| l.contains(&format!(":{port}")));
            if win.get_lobby_open() && mine.is_some() && st.waiting_since.is_none() {
                st.waiting_since = Some(Instant::now());
            }
            if win.get_lobby_open() && mine.is_some() && st.waiting_since.is_some_and(|t| t.elapsed() > Duration::from_millis(200)) {
                println!("[guest] the lobby lists: {}", found[mine.unwrap()]);
                st.found_by = "beacon".into();
                shot("lobby_found_table");
                win.set_lobby_join_name("Gus".into());
                win.invoke_lobby_join_colour(2);
                win.invoke_lobby_fields();
                win.invoke_lobby_found(mine.unwrap() as i32);
                win.invoke_lobby_ok();
                st.stage = 1;
            } else if elapsed > Duration::from_secs(25) && win.get_lobby_open() {
                println!("[guest] no beacon heard in 25 s: joining by address");
                st.found_by = "address".into();
                win.set_lobby_address(format!("127.0.0.1:{port}").into());
                win.set_lobby_join_name("Gus".into());
                win.invoke_lobby_join_colour(2);
                win.invoke_lobby_fields();
                win.invoke_lobby_ok();
                st.stage = 1;
            }
            return;
        }
        if role == "guest" && st.stage == 1 {
            if win.get_room_open() && win.get_room_pick() {
                let seats = win.get_room_seats();
                let closed_free = (0..seats.row_count()).any(|i| seats.row_data(i).is_some_and(|r| r.state == 0 && (r.seat == "East" || r.seat == "West")));
                st.closed_offered = closed_free;
                let north_free = seats.row_data(0).is_some_and(|r| r.state == 0);
                if north_free {
                    shot("seat_board");
                    win.invoke_room_seat(0);
                    st.stage = 2;
                }
            }
            return;
        }
        if role == "host" && st.stage == 0 {
            if win.get_room_open() {
                let seats = win.get_room_seats();
                let north = seats.row_data(0).map(|r| r.who.to_string()).unwrap_or_default();
                if north.contains("Gus") {
                    st.room_seen = true;
                    st.room_guest_listed = !win.get_room_addresses().is_empty() && win.get_room_addresses().contains(&format!(":{port}"));
                    if st.waiting_since.is_none() {
                        st.waiting_since = Some(Instant::now());
                    }
                    if st.waiting_since.is_some_and(|t| t.elapsed() > Duration::from_millis(300)) {
                        shot("waiting_room");
                        st.room_ready = buttons(&win);
                        win.invoke_room_start();
                        st.stage = 2;
                    }
                }
            }
            return;
        }
        if st.stage == 2 {
            let (phase, _t, _th) = ctl2.info();
            if phase.is_some() && !win.get_room_open() {
                st.stage = 3;
            }
            return;
        }

        if mode == "vanish" && role == "guest" {
            let lost = ctl2.shared.lock().unwrap().lost_text.clone();
            if !st.kv.iter().any(|(k, _)| k == "lost_ms") && ((!lost.is_empty() && win.get_overlay_open()) || win.get_lp_open()) {
                st.kv.push(("lost_ms".into(), now_ms().to_string()));
                st.kv.push(("overlay_title".into(), if win.get_lp_open() { win.get_lp_title() } else { win.get_overlay_title() }.to_string()));
                st.kv.push(("overlay".into(), if win.get_lp_open() { win.get_lp_text() } else { win.get_overlay_text() }.to_string().replace('\n', " ")));
                st.kv.push(("status".into(), win.get_status_text().to_string()));
                if !win.get_lp_open() {
                    finish(&st, &win, true);
                    return;
                }
                let before = ctl2.shared.lock().unwrap().board_no;
                st.kv.push(("board_before".into(), before.to_string()));
                shot("host_vanished_offer");
                win.invoke_lp_choose(0);
                return;
            }
            if let Some(before) = st.kv.iter().find(|(k, _)| k == "board_before").and_then(|(_, v)| v.parse::<i64>().ok()) {
                let s = ctl2.shared.lock().unwrap();
                let hosting = matches!(s.net.as_ref().map(|n| &n.role), Some(together::Role::Host(_)));
                let board = s.game.as_ref().filter(|g| g.phase == Phase::Bidding).map(|g| g.board.board_number);
                if let (true, Some(b)) = (hosting, board.filter(|b| *b > before)) {
                    drop(s);
                    st.kv.push(("board_after".into(), b.to_string()));
                    st.kv.push(("status_after".into(), win.get_status_text().to_string()));
                    finish(&st, &win, true);
                }
                return;
            }
        }
        let (phase, tricks, thinking) = ctl2.info();
        let played = played_count(&ctl2);
        if let Some(t) = st.held_until {
            if Instant::now() < t {
                return;
            }
            st.held_until = None;
        }
        if role == "guest" {
            let s = ctl2.shared.lock().unwrap();
            if let (Some(g), Some(together::Role::Guest(gs))) = (s.game.as_ref(), s.net.as_ref().map(|n| &n.role)) {
                if g.phase != Phase::Done {
                    let me = gs.seat.unwrap_or(NORTH);
                    for seat in 0..4u8 {
                        let shown = g.board.hands[seat as usize].as_ref().map(|h| !h.cards.is_empty()).unwrap_or(false);
                        if shown && seat != me && Some(seat) != g.dummy() {
                            st.masked = false;
                        }
                    }
                }
            }
        }
        if role == "guest" && st.hint_tried && !st.kv.iter().any(|(k, _)| k == "hint_note") {
            st.kv.push(("hint_note".into(), win.get_note_text().to_string()));
        }
        if role == "guest" && mode == "full" && !st.shot_mid {
            if let Ok(t) = std::fs::read_to_string(dir2.join("hold_at")) {
                if t.trim().parse::<usize>().ok() == Some(played) && tricks >= 3 {
                    st.shot_mid = true;
                    shot("table_mid_play");
                    st.kv.push(("mid_labels".into(), (0..4).map(|p| label(&win, p)).collect::<Vec<_>>().join(" | ")));
                    st.kv.push(("mid_played".into(), played.to_string()));
                    st.kv.push(("mid_buttons".into(), buttons(&win)));
                    st.kv.push(("mid_geom".into(), geometry(&win)));
                }
            }
        }
        let my_turn_bid = phase == Some(Phase::Bidding) && win.get_bidding_open() && win.get_can_pass();
        let my_turn_play = phase == Some(Phase::Play) && (win.get_play_south() || win.get_play_north());
        if (phase == Some(Phase::Bidding) || phase == Some(Phase::Play)) && !thinking {
            let bottom = label(&win, 2);
            if my_turn_bid || my_turn_play {
                if st.bottom_turn.is_empty() || st.bottom_turn.starts_with("false") {
                    st.bottom_turn = format!("{} ({bottom})", bottom.contains("YOUR"));
                }
            } else if st.others_turn.is_empty() || st.others_turn.starts_with("false") {
                let any = (0..4).filter(|p| *p != 2).any(|p| {
                    let l = label(&win, p);
                    l.contains("to call") || l.contains("to play")
                });
                let labels: Vec<String> = (0..4).map(|p| label(&win, p)).collect();
                st.others_turn = format!("{any} ({})", labels.join(" | "));
                if st.names.is_empty() && phase == Some(Phase::Bidding) {
                    st.names = labels.join(" | ");
                }
            }
        }
        if mode == "multi" {
            let nboards: i64 = env("BIQ_NETWIN_BOARDS").parse().unwrap_or(1);
            let board = ctl2.shared.lock().unwrap().game.as_ref().map(|g| g.board.board_number).unwrap_or(0);
            if st.done && board != st.last_board && matches!(phase, Some(Phase::Bidding) | Some(Phase::Play)) {
                st.done = false;
                st.voted = false;
                st.bid_made = false;
                st.waiting_since = None;
            }
            match phase {
                Some(Phase::Bidding) if my_turn_bid && !thinking => {
                    if !st.bid_made {
                        st.bid_made = true;
                        let buttons = win.get_bid_buttons();
                        let first = (0..buttons.row_count()).filter_map(|i| buttons.row_data(i)).find(|b| b.enabled);
                        if let Some(b) = first {
                            win.invoke_bid(b.level, b.strain);
                            return;
                        }
                    }
                    win.invoke_pass();
                }
                Some(Phase::Play) if my_turn_play && !thinking => {
                    let hand = if win.get_play_south() { win.get_south() } else { win.get_north() };
                    if let Some(c) = (0..hand.row_count()).filter_map(|i| hand.row_data(i)).find(|c| c.legal) {
                        win.invoke_card_clicked(c.code);
                    }
                }
                Some(Phase::Done) => {
                    if !st.done {
                        st.done = true;
                        st.last_board = board;
                        let (auction, plays, outcome) = {
                            let s = ctl2.shared.lock().unwrap();
                            let g = s.game.as_ref().unwrap();
                            let auction: Vec<String> = g.board.auction.iter().map(bid_to_str).collect();
                            let plays: Vec<String> = g.board.tricks.iter().flat_map(|t| t.cards.iter().enumerate().map(move |(i, c)| format!("{}{}", seat_to_char(((t.leader as usize + i) % 4) as Seat), c.code52()))).collect();
                            let o = g.outcome.as_ref().map(|o| format!("{:?} {} {} {}", o.contract.map(|c| (c.level, suit_to_char(c.suit), seat_to_char(c.declarer))), o.declarer_tricks, o.ns_score, o.ew_score)).unwrap_or_default();
                            (auction.join(" "), plays.join(" "), o)
                        };
                        st.kv.push((format!("b{board}"), format!("{auction} / {plays} / {outcome}")));
                        {
                            let s = ctl2.shared.lock().unwrap();
                            let g = s.game.as_ref().unwrap();
                            st.kv.push((format!("deal{board}"), format!("{}|{}|{}", biq_core::pavlicek::deal_id(&g.original), seat_to_char(g.board.dealer), g.board.vul().value())));
                        }
                        let secs = st.board_since.map(|t| t.elapsed().as_secs_f64()).unwrap_or(0.0);
                        st.kv.push((format!("secs{board}"), format!("{secs:.2}")));
                        st.board_since = Some(Instant::now());
                        st.waiting_since = Some(Instant::now());
                    }
                    let last = board - first_board + 1 >= nboards;
                    if last && std::env::var("BIQ_NETWIN_END").is_ok() {
                        if !st.end_voted && st.waiting_since.is_some_and(|t| t.elapsed() > Duration::from_millis(300)) {
                            st.end_voted = true;
                            win.invoke_new_deal();
                        }
                        if win.get_me_open() {
                            let one = |t: String| t.replace('\n', " ; ");
                            st.kv.push(("end_title".into(), one(win.get_me_title().to_string())));
                            st.kv.push(("end_text".into(), one(win.get_me_text().to_string())));
                            shot("match_end");
                            if role == "guest" || dir2.join("guest.txt").exists() || st.waiting_since.is_some_and(|t| t.elapsed() > Duration::from_secs(40)) {
                                finish(&st, &win, true);
                            }
                        } else if st.waiting_since.is_some_and(|t| t.elapsed() > Duration::from_secs(60)) {
                            finish(&st, &win, false);
                        }
                        return;
                    }
                    if last {
                        let m = st.masked.to_string();
                        if !st.kv.iter().any(|(k, _)| k == "masked") {
                            st.kv.push(("masked".into(), m));
                        }
                        if role == "guest" || dir2.join("guest.txt").exists() || st.waiting_since.is_some_and(|t| t.elapsed() > Duration::from_secs(30)) {
                            finish(&st, &win, true);
                        }
                    } else if !st.voted && st.waiting_since.is_some_and(|t| t.elapsed() > Duration::from_millis(300)) {
                        st.voted = true;
                        win.invoke_new_deal();
                    }
                }
                _ => {}
            }
            return;
        }
        if role == "host" && st.done && st.closing.is_none() && matches!(phase, Some(Phase::Bidding) | Some(Phase::Play) | Some(Phase::Done)) {
            let board = ctl2.shared.lock().unwrap().game.as_ref().map(|g| g.board.board_number).unwrap_or(0);
            if board == first_board + 1 {
                st.kv.push(("board2".into(), board.to_string()));
                st.closing = Some(Instant::now());
            }
        }
        if role == "host" && st.closing.is_some() && (dir2.join("guest.txt").exists() || st.closing.is_some_and(|t| t.elapsed() > Duration::from_secs(30))) {
            finish(&st, &win, true);
            return;
        }
        match phase {
            Some(Phase::Bidding) if my_turn_bid && !thinking => {
                if !st.bid_made {
                    st.bid_made = true;
                    let buttons = win.get_bid_buttons();
                    let first = (0..buttons.row_count()).filter_map(|i| buttons.row_data(i)).find(|b| b.enabled);
                    if let Some(b) = first {
                        win.invoke_bid(b.level, b.strain);
                        return;
                    }
                }
                win.invoke_pass();
            }
            Some(Phase::Play) if my_turn_play && !thinking => {
                if role == "host" && mode == "vanish" && played >= 8 {
                    let _ = std::fs::write(dir2.join("host_holding"), "1");
                    return;
                }
                if role == "host" && mode == "full" && !st.marker_written && tricks >= 4 {
                    st.marker_written = true;
                    let _ = std::fs::write(dir2.join("hold_at"), played.to_string());
                    shot("table_mid_play");
                    st.kv.push(("mid_labels".into(), (0..4).map(|p| label(&win, p)).collect::<Vec<_>>().join(" | ")));
                    st.kv.push(("mid_played".into(), played.to_string()));
                    st.kv.push(("mid_buttons".into(), buttons(&win)));
                    st.kv.push(("mid_geom".into(), geometry(&win)));
                    st.held_until = Some(Instant::now() + Duration::from_millis(2500));
                    return;
                }
                let claimer = (mode == "claim_host" && role == "host") || (mode == "claim_guest" && role == "guest");
                if claimer && (6..=11).contains(&tricks) && (played as u32) + 1 > st.claim_tries {
                    st.claim_tries = played as u32 + 1;
                    println!("[{role}] claim try at trick {tricks} (card {played}); note before: {}", win.get_note_text());
                    win.invoke_claim();
                    st.held_until = Some(Instant::now() + Duration::from_millis(1500));
                    return;
                }
                if role == "host" && mode == "full" && tricks >= 9 && !st.claim_tried {
                    st.claim_tried = true;
                    win.invoke_claim();
                    st.held_until = Some(Instant::now() + Duration::from_millis(2500));
                    return;
                }
                if role == "guest" && mode == "full" && tricks >= 2 && !st.hint_tried {
                    st.hint_tried = true;
                    win.invoke_hint();
                    st.held_until = Some(Instant::now() + Duration::from_millis(2500));
                    return;
                }
                let hand = if win.get_play_south() { win.get_south() } else { win.get_north() };
                let legal_cards = (0..hand.row_count()).filter_map(|i| hand.row_data(i)).filter(|c| c.legal);
                let pick = if claimer { legal_cards.min_by_key(|c| Card::from_code52(c.code as u8).rank) } else { legal_cards.into_iter().next() };
                if let Some(c) = pick {
                    win.invoke_card_clicked(c.code);
                }
            }
            Some(Phase::Done) if mode == "full" || mode.starts_with("claim") => {
                if !st.done && mode == "full" && !ctl2.shared.lock().unwrap().can_compare() {
                    let since = *st.done_wait.get_or_insert_with(Instant::now);
                    if since.elapsed() < Duration::from_secs(180) {
                        return;
                    }
                }
                if !st.done {
                    st.done = true;
                    if mode == "full" {
                        let (line, can, board) = {
                            let s = ctl2.shared.lock().unwrap();
                            (s.rooms.closed.as_ref().map(biq_ui::rooms::room_line).unwrap_or_default(), s.can_compare(), s.rooms.closed.as_ref().map(|c| c.board_number).unwrap_or(0))
                        };
                        st.kv.push(("closed_line".into(), line));
                        st.kv.push(("closed_board".into(), board.to_string()));
                        st.kv.push(("can_compare".into(), can.to_string()));
                        st.kv.push(("rooms_text".into(), win.get_score_rooms().to_string().replace('\n', " | ")));
                        win.invoke_compare();
                        st.kv.push(("compare_open".into(), win.get_cmp_open().to_string()));
                        biq_ui::headless::press(&win, &String::from(char::from(slint::platform::Key::End)));
                        st.kv.push(("compare_pos".into(), win.get_cmp_pos().to_string()));
                        shot("compare");
                        biq_ui::headless::press(&win, &String::from(char::from(slint::platform::Key::Escape)));
                        st.kv.push(("compare_closed".into(), (!win.get_cmp_open()).to_string()));
                    }
                    if mode == "full" {
                        win.invoke_scores();
                        let rows = win.get_sc_rows();
                        let cells: Vec<String> = (0..rows.row_count()).map(|i| { let r = rows.row_data(i).unwrap(); (0..7).map(|c| r.cells.row_data(c).map(|x| x.to_string()).unwrap_or_default()).collect::<Vec<_>>().join(";") }).collect();
                        st.kv.push(("scores_cells".into(), cells.join(" / ")));
                        st.kv.push(("scores_summary".into(), win.get_sc_summary().to_string()));
                        let qss = ctl2.shared.lock().unwrap().table.to_qss();
                        let q: Vec<&str> = qss.lines().filter(|l| !l.contains("_system")).collect();
                        st.kv.push(("scores_qss".into(), q.join("|")));
                        win.invoke_sc_close();
                    }
                    shot("score");
                    let (auction, plays, outcome, board) = {
                        let s = ctl2.shared.lock().unwrap();
                        let g = s.game.as_ref().unwrap();
                        let auction: Vec<String> = g.board.auction.iter().map(bid_to_str).collect();
                        let plays: Vec<String> = g.board.tricks.iter().flat_map(|t| t.cards.iter().enumerate().map(move |(i, c)| format!("{}{}", seat_to_char(((t.leader as usize + i) % 4) as Seat), c.code52()))).collect();
                        let o = g.outcome.as_ref().map(|o| format!("{:?} {} {} {}", o.contract.map(|c| (c.level, suit_to_char(c.suit), seat_to_char(c.declarer))), o.declarer_tricks, o.ns_score, o.ew_score)).unwrap_or_default();
                        (auction.join(" "), plays.join(" "), o, g.board.board_number)
                    };
                    let seat = ctl2.shared.lock().unwrap().human;
                    st.kv.extend([("auction".into(), auction), ("plays".into(), plays), ("outcome".into(), outcome), ("board".into(), board.to_string()), ("title".into(), win.get_result_title().to_string()), ("seat".into(), seat_to_char(seat).to_string())]);
                    { let v = st.masked.to_string(); st.kv.push(("masked".into(), v)); }
                    { let v = st.found_by.clone(); st.kv.push(("found_by".into(), v)); }
                    { let v = st.others_turn.clone(); st.kv.push(("others_turn".into(), v)); }
                    { let v = st.bottom_turn.clone(); st.kv.push(("bottom_turn".into(), v)); }
                    { let v = st.names.clone(); st.kv.push(("names".into(), v)); }
                    { let v = st.room_seen.to_string(); st.kv.push(("room_seen".into(), v)); }
                    { let v = st.room_guest_listed.to_string(); st.kv.push(("room_guest_listed".into(), v)); }
                    { let v = st.closed_offered.to_string(); st.kv.push(("closed_offered".into(), v)); }
                    let clears = ctl2.shared.lock().unwrap().net.as_ref().map(|n| n.clears).unwrap_or(0);
                    st.kv.push(("clears".into(), clears.to_string()));
                    st.kv.push(("next_text".into(), win.get_next_deal_text().to_string()));
                    st.kv.push(("done_buttons".into(), buttons(&win)));
                    st.kv.push(("tricks_played".into(), tricks.to_string()));
                    { let v = st.room_ready.clone(); st.kv.push(("room_ready".into(), v)); }
                    st.waiting_since = Some(Instant::now());
                }
                if !st.voted && st.waiting_since.is_some_and(|t| t.elapsed() > Duration::from_millis(700)) {
                    st.voted = true;
                    win.invoke_new_deal();
                }
            }
            Some(Phase::Bidding) if st.done => {
                let board = ctl2.shared.lock().unwrap().game.as_ref().map(|g| g.board.board_number).unwrap_or(0);
                if board == first_board + 1 {
                    if st.closing.is_none() {
                        st.kv.push(("board2".into(), board.to_string()));
                        st.closing = Some(Instant::now());
                        if role == "guest" {
                            finish(&st, &win, true);
                            return;
                        }
                    }
                    if dir2.join("guest.txt").exists() || st.closing.is_some_and(|t| t.elapsed() > Duration::from_secs(30)) {
                        finish(&st, &win, true);
                    }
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

fn main() {
    biq_ui::testenv::isolate();
    match std::env::var("BIQ_NETWIN_ROLE").as_deref() {
        Ok(r @ ("host" | "guest")) => {
            let r = r.to_string();
            child(&r);
        }
        _ => parent(),
    }
}
