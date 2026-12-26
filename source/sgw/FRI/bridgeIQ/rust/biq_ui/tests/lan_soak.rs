// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
mod common;
use biq_core::game::Phase;
use biq_core::models::*;
use biq_net::bot::{self, BotReport};
use biq_net::client::{Guest, GuestConfig, GuestEvent};
use biq_net::guest::GuestTable;
use biq_net::host::Who;
use biq_net::protocol::{Message, MessageType};
use biq_net::server::ServerEvent;
use common::*;
use serde_json::{Value, json};
use std::collections::{BTreeSet, HashSet};
use std::io::{BufRead, BufReader, Write};
use std::path::PathBuf;
use std::process::{Child, ChildStdin, Command, Stdio};
use std::sync::mpsc::{Receiver, Sender, channel};
use std::time::{Duration, Instant};

const HANG: Duration = Duration::from_secs(120);
const VENV_PYTHON: &str = "/home/user/sgw/FRI/bridgeIQ/venv/bin/python";
const GUEST_SEATS: [Seat; 3] = [NORTH, EAST, WEST];

fn contract_text(c: &Contract) -> String {
    format!("{}{}{}{}", c.level, suit_to_char(c.suit), if c.redoubled { "XX" } else if c.doubled { "X" } else { "" }, seat_to_char(c.declarer))
}

fn connect(port: u16, name: &str, seat: Seat) -> Option<(Guest, Receiver<GuestEvent>)> {
    let t0 = Instant::now();
    while t0.elapsed() < Duration::from_secs(30) {
        let (g, rx) = Guest::start(GuestConfig::new("127.0.0.1", port, name, Some(seat)));
        match rx.recv_timeout(Duration::from_secs(5)) {
            Ok(GuestEvent::Connected { .. }) => return Some((g, rx)),
            _ => std::thread::sleep(Duration::from_millis(100)),
        }
    }
    None
}

fn guest_worker() -> ! {
    let var = |k: &str| std::env::var(k).unwrap_or_else(|_| panic!("{k} not set"));
    let port: u16 = var("BIQ_LAN_PORT").parse().unwrap();
    let seat = seat_from_char(var("BIQ_LAN_SEAT").chars().next().unwrap()).unwrap();
    let name = var("BIQ_LAN_NAME");
    let idx: i64 = var("BIQ_LAN_IDX").parse().unwrap();
    let (cmd_tx, cmd_rx) = channel::<String>();
    std::thread::spawn(move || {
        for l in std::io::stdin().lock().lines().map_while(Result::ok) {
            let _ = cmd_tx.send(l);
        }
        let _ = cmd_tx.send("STOP".into());
    });
    let say = |s: String| {
        println!("{s}");
        let _ = std::io::stdout().flush();
    };
    let Some((mut guest, mut rx)) = connect(port, &name, seat) else {
        say("ERROR could not sit down".into());
        biq_core::game::exit_clean(2);
    };
    say(format!("SEATED {}", seat_to_char(seat)));
    let mut table = GuestTable::new(seat);
    let mut rep = BotReport::default();
    let (mut board_no, mut first_bid, mut reported, mut voted, mut ignore, mut rejoined) = (-1i64, false, true, true, false, false);
    let (mut pending_drop, mut leave_after, mut mask_ok) = (false, false, true);
    let mut done_at: Option<Instant> = None;
    let mut rejoin_wait: Option<Instant> = None;
    loop {
        while let Ok(c) = cmd_rx.try_recv() {
            match c.as_str() {
                "DROP" => pending_drop = true,
                "LEAVE" => leave_after = true,
                _ => {
                    guest.leave();
                    biq_core::game::exit_clean(0);
                }
            }
        }
        if let Ok(ev) = rx.recv_timeout(Duration::from_millis(20)) {
            match &ev {
                GuestEvent::Message(m) if m.ty == MessageType::DealStart && m.payload.get("reveal_dummy").is_none() => {
                    board_no = m.payload.get("board_number").and_then(Value::as_i64).unwrap_or(-1);
                    first_bid = board_no.rem_euclid(4) == idx;
                    rep = BotReport::default();
                    rep.seat = Some(seat);
                    (reported, voted, ignore, rejoined, done_at) = (false, false, false, false, None);
                    mask_ok = m.payload.get("hands").and_then(Value::as_object).is_some_and(|h| h.iter().all(|(k, v)| v.get("cards").is_some() == (k.chars().next() == Some(seat_to_char(seat)))));
                }
                GuestEvent::Message(m) if m.ty == MessageType::StateResponse => {
                    if rejoin_wait.take().is_some() {
                        rejoined = true;
                    } else if board_no < 0 {
                        ignore = true;
                        reported = true;
                        voted = true;
                        board_no = 0;
                    }
                }
                _ => {}
            }
            if matches!(ev, GuestEvent::Disconnected | GuestEvent::HostLeft | GuestEvent::Failed { .. }) {
                say(format!("ERROR connection lost: {ev:?}"));
                biq_core::game::exit_clean(2);
            }
            bot::feed(&mut table, &guest, ev, &mut rep);
            if rejoined && !reported {
                if let Some(g) = &table.game {
                    board_no = g.board.board_number;
                }
            }
        }
        bot::act(&mut table, &guest, &mut first_bid, &mut rep);
        if let Some(t0) = rejoin_wait {
            if t0.elapsed() > Duration::from_secs(20) {
                say("ERROR no state after the rejoin".into());
                biq_core::game::exit_clean(2);
            }
        }
        let mid_play = table.game.as_ref().is_some_and(|g| g.phase == Phase::Play && g.board.tricks.len() >= 2);
        if pending_drop && mid_play && rejoin_wait.is_none() {
            pending_drop = false;
            guest.drop_connection();
            std::thread::sleep(Duration::from_millis(150));
            let Some((g2, rx2)) = connect(port, &name, seat) else {
                say("ERROR could not sit down again".into());
                biq_core::game::exit_clean(2);
            };
            (guest, rx) = (g2, rx2);
            table = GuestTable::new(seat);
            rep.errors.clear();
            rejoin_wait = Some(Instant::now());
        }
        let over = table.game.as_ref().is_some_and(|g| g.phase == Phase::Done);
        if over && !reported && !ignore {
            let at = *done_at.get_or_insert_with(Instant::now);
            if table.host_result.is_some() || at.elapsed() > Duration::from_millis(1500) {
                bot::finish(&table, &mut rep);
                let o = rep.outcome.clone().unwrap();
                let plays: Vec<Value> = rep.tricks.iter().flat_map(|t| t.cards.iter().enumerate().map(move |(i, c)| json!([seat_to_char(((t.leader as usize + i) % 4) as Seat).to_string(), c.to_str()]))).collect();
                say(format!(
                    "BOARD {}",
                    json!({"board": board_no, "auction": rep.auction, "contract": o.contract.as_ref().map(contract_text), "declarer_tricks": o.declarer_tricks, "ns_score": o.ns_score, "ew_score": o.ew_score,
                        "plays": plays, "host_result": rep.host_result.map(|r| json!([r.0, r.1, r.2])), "errors": rep.errors, "rejoined": rejoined, "mask_ok": mask_ok})
                ));
                reported = true;
                if leave_after {
                    guest.leave();
                    say("LEFT".into());
                    biq_core::game::exit_clean(0);
                }
                if !voted {
                    guest.send(&Message::new(MessageType::NextBoardVote, json!({"seat": seat_to_char(seat).to_string()})));
                    voted = true;
                }
            }
        }
    }
}

struct Proc {
    seat: Seat,
    name: String,
    python: bool,
    child: Child,
    stdin: Option<ChildStdin>,
    reported: Option<Value>,
    alive: bool,
}

fn spawn_guest(tx: &Sender<(usize, String)>, id: usize, port: u16, seat: Seat, name: &str, python: bool, tmp: &PathBuf) -> Proc {
    let mut cmd = if python {
        let mut c = Command::new(VENV_PYTHON);
        let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../bridgeIQ");
        c.arg(PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../tools/net_interop.py"))
            .args(["guestmulti", "127.0.0.1", &port.to_string(), &seat_to_char(seat).to_string(), name, &id.to_string()])
            .current_dir(root)
            .env("QT_QPA_PLATFORM", "offscreen")
            .env("BIQ_LOG_DIR", tmp.join("pylog"))
            .env("HOME", tmp)
            .env("XDG_CONFIG_HOME", tmp.join("config"))
            .env("XDG_CACHE_HOME", tmp.join("cache"));
        c
    } else {
        let mut c = Command::new(std::env::current_exe().unwrap());
        c.env("BIQ_LAN_ROLE", "guest").env("BIQ_LAN_PORT", port.to_string()).env("BIQ_LAN_SEAT", seat_to_char(seat).to_string()).env("BIQ_LAN_NAME", name).env("BIQ_LAN_IDX", id.to_string());
        c
    };
    let mut child = cmd
        .env("IQ_LLM_BASE_URL", "http://127.0.0.1:9/v1")
        .env("IQ_LLM_KEEP_WARM", "0")
        .env_remove("BIQ_LAN_SOAK")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::inherit())
        .spawn()
        .expect("spawn a guest");
    let out = child.stdout.take().unwrap();
    let stdin = child.stdin.take();
    let tx = tx.clone();
    std::thread::spawn(move || {
        for l in BufReader::new(out).lines().map_while(Result::ok) {
            if tx.send((id, l)).is_err() {
                break;
            }
        }
    });
    Proc { seat, name: name.into(), python, child, stdin, reported: None, alive: true }
}

fn command(p: &mut Proc, c: &str) {
    if let Some(s) = p.stdin.as_mut() {
        let _ = writeln!(s, "{c}");
        let _ = s.flush();
    }
}

fn status(key: &str) -> u64 {
    std::fs::read_to_string("/proc/self/status")
        .ok()
        .and_then(|t| t.lines().find(|l| l.starts_with(key)).and_then(|l| l.split_whitespace().nth(1).and_then(|v| v.parse().ok())))
        .unwrap_or(0)
}

fn fds() -> usize {
    std::fs::read_dir("/proc/self/fd").map(|d| d.count()).unwrap_or(0)
}

fn tcp_conns(port: u16) -> usize {
    let mut inodes: HashSet<String> = HashSet::new();
    if let Ok(d) = std::fs::read_dir("/proc/self/fd") {
        for e in d.flatten() {
            if let Ok(l) = std::fs::read_link(e.path()) {
                if let Some(i) = l.to_string_lossy().strip_prefix("socket:[").and_then(|s| s.strip_suffix(']')) {
                    inodes.insert(i.to_string());
                }
            }
        }
    }
    let want = format!(":{port:04X}");
    let mut n = 0;
    for f in ["/proc/net/tcp", "/proc/net/tcp6"] {
        for l in std::fs::read_to_string(f).unwrap_or_default().lines().skip(1) {
            let c: Vec<&str> = l.split_whitespace().collect();
            if c.len() > 9 && c[1].ends_with(&want) && c[3] != "0A" && inodes.contains(c[9]) {
                n += 1;
            }
        }
    }
    n
}

fn slope(xs: &[f64], ys: &[f64]) -> f64 {
    let n = xs.len() as f64;
    if xs.len() < 2 {
        return 0.0;
    }
    let (mx, my) = (xs.iter().sum::<f64>() / n, ys.iter().sum::<f64>() / n);
    let num: f64 = xs.iter().zip(ys).map(|(x, y)| (x - mx) * (y - my)).sum();
    let den: f64 = xs.iter().map(|x| (x - mx) * (x - mx)).sum();
    if den == 0.0 { 0.0 } else { num / den }
}

fn summary_of_json(v: &Value) -> Summary {
    Summary {
        auction: v["auction"].as_array().map(|a| a.iter().map(|x| x.as_str().unwrap_or("?").to_string()).collect()).unwrap_or_default(),
        contract: v["contract"].as_str().map(String::from),
        declarer_tricks: v["declarer_tricks"].as_i64().unwrap_or(-1),
        ns_score: v["ns_score"].as_i64().unwrap_or(0),
        ew_score: v["ew_score"].as_i64().unwrap_or(0),
        plays: v["plays"].as_array().map(|a| a.iter().filter_map(|p| Some((seat_from_char(p[0].as_str()?.chars().next()?)?, Card::from_str(p[1].as_str()?)?))).collect()).unwrap_or_default(),
    }
}

fn pump(h: &mut Host, votes: &mut BTreeSet<Seat>, wait: Duration) {
    let mut first = true;
    loop {
        let ev = if first { h.rx.recv_timeout(wait).ok() } else { h.rx.try_recv().ok() };
        first = false;
        match ev {
            Some(ev) => {
                if let ServerEvent::Message { seat, msg } = &ev {
                    if msg.ty == MessageType::NextBoardVote {
                        votes.insert(*seat);
                    }
                }
                let mut a = h.table.on_event(&ev);
                h.log.append(&mut a);
            }
            None => break,
        }
    }
    h.log.clear();
}

fn step(h: &mut Host, votes: &mut BTreeSet<Seat>) -> Result<bool, String> {
    pump(h, votes, Duration::from_millis(2));
    let Some((_, who)) = h.table.turn() else { return Ok(false) };
    match who {
        Who::Computer => h.table.computer_step(),
        Who::Local => {
            let g = h.table.game.as_ref().unwrap();
            if g.phase == Phase::Bidding {
                let legal = g.legal_calls();
                let bid = if h.first_bid { legal.iter().find(|b| !b.is_pass && !b.is_double && !b.is_redouble).cloned() } else { None }.unwrap_or_else(biq_core::game::pass);
                h.first_bid = false;
                h.table.local_call(bid)?;
            } else {
                let c = g.legal_plays().first().copied().ok_or("no legal card")?;
                h.table.local_card(c)?;
            }
            Ok(true)
        }
        Who::Guest => {
            pump(h, votes, Duration::from_millis(10));
            Ok(false)
        }
    }
}

fn wait_seated(h: &mut Host, votes: &mut BTreeSet<Seat>, n: usize, limit: Duration) -> bool {
    let t0 = Instant::now();
    while h.table.server.guest_seats().len() < n {
        if t0.elapsed() > limit {
            return false;
        }
        pump(h, votes, Duration::from_millis(20));
    }
    true
}

fn drain_errors(lines: &Receiver<(usize, String)>, procs: &mut [Proc], problems: &mut Vec<String>) {
    while let Ok((id, l)) = lines.try_recv() {
        if let Some(j) = l.strip_prefix("BOARD ") {
            procs[id].reported = serde_json::from_str(j).ok();
        } else if l.starts_with("ERROR") || l.contains("Traceback") {
            problems.push(format!("{}: {l}", procs[id].name));
            procs[id].alive = false;
        }
    }
}

fn main() {
    biq_ui::testenv::isolate();
    if std::env::var("BIQ_LAN_ROLE").as_deref() == Ok("guest") {
        guest_worker();
    }
    let Some(n) = std::env::var("BIQ_LAN_SOAK").ok().and_then(|v| v.parse::<usize>().ok()) else {
        println!("lan_soak: BIQ_LAN_SOAK=N not set, nothing to do");
        biq_core::game::exit_clean(0);
    };
    let python = std::env::var("BIQ_LAN_PY").as_deref() == Ok("1");
    let first: i64 = std::env::var("BIQ_LAN_START").ok().and_then(|v| v.parse().ok()).unwrap_or(3);
    let home = biq_ui::testenv::real_home();
    let out = std::env::var("BIQ_LAN_OUT").map(PathBuf::from).unwrap_or_else(|_| home.join("sgw/out/lan_soak"));
    std::fs::create_dir_all(&out).unwrap();
    let stamp = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0);
    let variant = if python { "python" } else { "rust" };
    let work = out.join(format!("work_{variant}_{stamp}_{}", std::process::id()));
    std::fs::create_dir_all(&work).unwrap();
    unsafe {
        std::env::set_var("BIQ_LOG_DIR", work.join("log"));
        std::env::set_var("IQ_LLM_KEEP_WARM", "0");
        std::env::set_var("IQ_LLM_BASE_URL", "http://127.0.0.1:9/v1");
    }
    let csv_path = out.join(format!("lan_{variant}_{stamp}.csv"));
    let mut csv = std::fs::File::create(&csv_path).unwrap();
    writeln!(csv, "n,board,contract,declarer_tricks,ns_score,play_secs,board_secs,rss_kb,threads,fds,tcp,guests,agree,event,problems").unwrap();
    println!("lan_soak ({variant}): {n} boards from board {first}, csv {}", csv_path.display());

    let mut h = start_host(SOUTH, vec![], "");
    let port = h.port;
    let (tx, lines) = channel::<(usize, String)>();
    let mut procs: Vec<Proc> = GUEST_SEATS.iter().enumerate().map(|(i, s)| spawn_guest(&tx, i, port, *s, &format!("Guest{i}"), python && *s == EAST, &work)).collect();
    let mut votes: BTreeSet<Seat> = BTreeSet::new();
    let mut failures: Vec<String> = vec![];
    let (mut desyncs, mut rejoins_asked, mut rejoins_ok, mut leaves, mut played) = (0usize, 0usize, 0usize, 0usize, 0usize);
    let (mut secs, mut idxs, mut rss, mut thr, mut fdv, mut tcp): (Vec<f64>, Vec<f64>, Vec<f64>, Vec<f64>, Vec<f64>, Vec<f64>) = Default::default();
    let mut hung = false;
    let t_all = Instant::now();
    let seated_ok = wait_seated(&mut h, &mut votes, 3, Duration::from_secs(90));
    if !seated_ok {
        failures.push("the three guests did not all sit down within 90 s".into());
    }

    for i in 0..n {
        if !seated_ok {
            break;
        }
        let board = first + i as i64;
        let mut problems: Vec<String> = vec![];
        let mut event = String::new();
        let rust_ids: Vec<usize> = (0..3).filter(|k| !procs[*k].python).collect();
        let dropper = if (i + 1) % 20 == 0 { Some(rust_ids[((i + 1) / 20) % rust_ids.len()]) } else { None };
        if let Some(k) = dropper {
            command(&mut procs[k], "DROP");
            rejoins_asked += 1;
            event.push_str(&format!("drop {};", procs[k].name));
        }
        let leaver = if (i + 1) % 50 == 0 && i + 1 < n { Some(rust_ids[((i + 1) / 50 + 1) % rust_ids.len()]) } else { None };
        if let Some(k) = leaver {
            command(&mut procs[k], "LEAVE");
            event.push_str(&format!("leave {};", procs[k].name));
        }
        for p in procs.iter_mut() {
            p.reported = None;
        }
        votes.clear();
        let t0 = Instant::now();
        h.deal(board);
        h.first_bid = board.rem_euclid(4) == 3;
        let mut stuck = false;
        while h.table.phase() != Some(Phase::Done) {
            if t0.elapsed() > HANG {
                stuck = true;
                break;
            }
            if let Err(e) = step(&mut h, &mut votes) {
                problems.push(format!("host step: {e}"));
                break;
            }
            drain_errors(&lines, &mut procs, &mut problems);
        }
        let play_secs = t0.elapsed().as_secs_f64();
        if stuck {
            problems.push("hang: the board did not finish within 120 s".into());
            hung = true;
        }
        let wait_from = Instant::now();
        let host_sum = if h.table.phase() == Some(Phase::Done) { Some(h.summary()) } else { None };
        while !stuck && procs.iter().any(|p| p.alive && p.reported.is_none()) && wait_from.elapsed() < Duration::from_secs(60) {
            pump(&mut h, &mut votes, Duration::from_millis(5));
            drain_errors(&lines, &mut procs, &mut problems);
        }
        for p in procs.iter().filter(|p| p.alive && p.reported.is_none()) {
            problems.push(format!("hang: {} never reported the board", p.name));
            hung = true;
        }
        if let Some(hs) = &host_sum {
            for p in procs.iter().filter(|p| p.reported.is_some()) {
                let v = p.reported.as_ref().unwrap();
                if v["board"].as_i64() != Some(board) {
                    desyncs += 1;
                    problems.push(format!("desync: {} reported board {:?}, expected {board}", p.name, v["board"]));
                    continue;
                }
                let theirs = summary_of_json(v);
                let same = if v.get("plays").is_none() { theirs.contract == hs.contract } else { theirs == *hs };
                if !same {
                    desyncs += 1;
                    problems.push(format!("desync: {} saw {:?}, the host {:?}", p.name, theirs, hs));
                }
                if let Some(e) = v["errors"].as_array().filter(|e| !e.is_empty()) {
                    problems.push(format!("{}: errors {e:?}", p.name));
                }
                if v["mask_ok"].as_bool() == Some(false) {
                    problems.push(format!("{}: was sent a hand that is not its own", p.name));
                }
                if let Some(r) = v["host_result"].as_array().filter(|r| r.len() == 3) {
                    if (r[0].as_i64(), r[1].as_i64(), r[2].as_i64()) != (Some(hs.declarer_tricks), Some(hs.ns_score), Some(hs.ew_score)) {
                        desyncs += 1;
                        problems.push(format!("desync: {}'s BOARD_COMPLETE differs from the host's result", p.name));
                    }
                }
            }
        }
        if let Some(k) = dropper {
            let rejoined = procs[k].reported.as_ref().is_some_and(|v| v["rejoined"].as_bool() == Some(true));
            if !rejoined {
                problems.push(format!("{} did not rejoin on this board (or never reported it)", procs[k].name));
            } else if problems.iter().all(|p| !p.starts_with("desync")) {
                rejoins_ok += 1;
            }
        }
        if let Some(k) = leaver {
            let t1 = Instant::now();
            while h.table.server.guest_seats().contains(&procs[k].seat) && t1.elapsed() < Duration::from_secs(15) {
                pump(&mut h, &mut votes, Duration::from_millis(20));
                drain_errors(&lines, &mut procs, &mut problems);
            }
            if h.table.server.guest_seats().contains(&procs[k].seat) {
                problems.push(format!("the host still holds the seat of {} after it left", procs[k].name));
            }
            let _ = procs[k].child.wait();
            let seat = procs[k].seat;
            let name = format!("Guest{k}b{}", i + 1);
            procs[k] = spawn_guest(&tx, k, port, seat, &name, false, &work);
            if !wait_seated(&mut h, &mut votes, 3, Duration::from_secs(20)) {
                problems.push(format!("the new guest {name} did not sit down"));
            } else {
                leaves += 1;
            }
            votes.insert(seat);
        }
        votes.insert(SOUTH);
        if !stuck && i + 1 < n {
            let t2 = Instant::now();
            loop {
                pump(&mut h, &mut votes, Duration::from_millis(5));
                drain_errors(&lines, &mut procs, &mut problems);
                let humans: BTreeSet<Seat> = h.table.server.guest_seats().into_iter().chain(std::iter::once(SOUTH)).collect();
                if humans.iter().all(|s| votes.contains(s)) {
                    break;
                }
                if t2.elapsed() > Duration::from_secs(60) {
                    problems.push(format!("hang: the vote for the next board never completed (humans {humans:?}, votes {votes:?})"));
                    hung = true;
                    break;
                }
            }
        }
        let board_secs = t0.elapsed().as_secs_f64();
        let (r, t, f, c) = (status("VmRSS:"), status("Threads:"), fds(), tcp_conns(port));
        played += 1;
        secs.push(board_secs);
        idxs.push(i as f64);
        rss.push(r as f64);
        thr.push(t as f64);
        fdv.push(f as f64);
        tcp.push(c as f64);
        let (ct, tr, ns) = host_sum.as_ref().map(|s| (s.contract.clone().unwrap_or("pass".into()), s.declarer_tricks, s.ns_score)).unwrap_or(("?".into(), -1, 0));
        writeln!(csv, "{},{board},{ct},{tr},{ns},{play_secs:.3},{board_secs:.3},{r},{t},{f},{c},{},{},{},\"{}\"", i + 1, h.table.server.guest_seats().len(), problems.iter().all(|p| !p.starts_with("desync")) as u8, event, problems.join(" | ").replace('"', "'")).unwrap();
        let _ = csv.flush();
        println!("board {:>4} #{board:<5} {ct:<5} {tr:>2} tricks  {board_secs:.2}s  rss {r} kB  thr {t}  fds {f}  tcp {c} {event} {}", i + 1, problems.join(" | "));
        failures.extend(problems.into_iter().map(|p| format!("board {board}: {p}")));
        if hung {
            break;
        }
    }

    for p in procs.iter_mut() {
        command(p, "STOP");
        p.stdin = None;
    }
    let t_end = Instant::now();
    for p in procs.iter_mut() {
        while t_end.elapsed() < Duration::from_secs(5) && matches!(p.child.try_wait(), Ok(None)) {
            std::thread::sleep(Duration::from_millis(50));
        }
        if matches!(p.child.try_wait(), Ok(None)) {
            let _ = p.child.kill();
        }
        let _ = p.child.wait();
    }
    h.table.server.stop();
    std::thread::sleep(Duration::from_millis(500));
    let after = (status("VmRSS:"), status("Threads:"), fds(), tcp_conns(port));
    let mean = if secs.is_empty() { 0.0 } else { secs.iter().sum::<f64>() / secs.len() as f64 };
    let max = secs.iter().cloned().fold(0.0, f64::max);
    let (last, firstv) = (|v: &Vec<f64>| v.last().copied().unwrap_or(0.0), |v: &Vec<f64>| v.first().copied().unwrap_or(0.0));
    let mx = |v: &Vec<f64>| v.iter().cloned().fold(0.0, f64::max);
    let s100 = |v: &Vec<f64>| slope(&idxs, v) * 100.0;
    let mut text = String::new();
    text.push_str(&format!("variant: {variant}\nboards asked: {n}\nboards played: {played}\nfailures: {}\ndesyncs: {desyncs}\nhang: {hung}\n", failures.len()));
    text.push_str(&format!("rejoins: {rejoins_ok} OK of {rejoins_asked}\nleave-for-good and replaced: {leaves}\n"));
    text.push_str(&format!("seconds per board (all guests reported and voted): mean {mean:.3}, max {max:.3}\n"));
    text.push_str(&format!("host RSS kB: first {:.0}, last {:.0}, max {:.0}, slope per 100 boards {:+.0}\n", firstv(&rss), last(&rss), mx(&rss), s100(&rss)));
    text.push_str(&format!("host threads: first {:.0}, last {:.0}, max {:.0}, slope per 100 boards {:+.2}\n", firstv(&thr), last(&thr), mx(&thr), s100(&thr)));
    text.push_str(&format!("host fds: first {:.0}, last {:.0}, max {:.0}, slope per 100 boards {:+.2}\n", firstv(&fdv), last(&fdv), mx(&fdv), s100(&fdv)));
    text.push_str(&format!("host TCP connections: first {:.0}, last {:.0}, max {:.0}\n", firstv(&tcp), last(&tcp), mx(&tcp)));
    text.push_str(&format!("after the guests stopped and the server closed: rss {} kB, threads {}, fds {}, tcp {}\n", after.0, after.1, after.2, after.3));
    text.push_str(&format!("wall time {:.0} s\n", t_all.elapsed().as_secs_f64()));
    for f in failures.iter().take(40) {
        text.push_str(&format!("FAILURE {f}\n"));
    }
    let sum_path = out.join(format!("lan_{variant}_{stamp}_summary.txt"));
    std::fs::write(&sum_path, &text).unwrap();
    println!("\n{text}summary: {}", sum_path.display());
    let ok = failures.is_empty() && played == n;
    println!("{}", if ok { "LAN SOAK PASSED" } else { "LAN SOAK FAILED" });
    let _ = std::fs::remove_dir_all(&work);
    biq_core::game::exit_clean(if ok { 0 } else { 1 });
}
