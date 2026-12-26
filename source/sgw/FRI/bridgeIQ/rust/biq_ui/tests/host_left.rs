// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use biq_core::game::{Actor, Phase};
use biq_core::models::*;
use biq_net::client::GuestEvent;
use biq_ui::together::Role;
use biq_ui::{headless, hostleft, paths, Ctl, MainWindow};
use iq_pad::dev::PadEvent;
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

fn free_port() -> u16 {
    let l = std::net::TcpListener::bind("127.0.0.1:0").expect("a free port");
    l.local_addr().unwrap().port()
}

fn act(c: &Ctl) -> bool {
    enum Mv {
        Call(Bid),
        Card(Card),
    }
    let mv = {
        let s = c.shared.lock().unwrap();
        if s.left.prompt.is_some() || s.net.is_none() {
            return false;
        }
        let Some(g) = s.game.as_ref() else { return false };
        match (g.phase, g.actor()) {
            (Phase::Bidding, Actor::Human(_)) => {
                let bid = g.board.auction.iter().any(|b| !b.is_pass && !b.is_double && !b.is_redouble);
                Some(Mv::Call(if bid { Bid { is_pass: true, ..Default::default() } } else { Bid { level: 1, suit: Some(NOTRUMP), ..Default::default() } }))
            }
            (Phase::Play, Actor::Human(_)) => g.legal_plays().first().copied().map(Mv::Card),
            _ => None,
        }
    };
    match mv {
        Some(Mv::Call(b)) => c.net_human_call(b),
        Some(Mv::Card(k)) => c.net_human_card(k),
        None => false,
    }
}

fn run_until(movers: &[Ctl], limit: Duration, done: impl Fn() -> bool + 'static) -> bool {
    let timer = Timer::default();
    let t0 = Instant::now();
    let ok = Rc::new(std::cell::Cell::new(false));
    let ok2 = ok.clone();
    let movers: Vec<Ctl> = movers.to_vec();
    timer.start(TimerMode::Repeated, Duration::from_millis(25), move || {
        if done() {
            ok2.set(true);
            let _ = slint::quit_event_loop();
            return;
        }
        if t0.elapsed() > limit {
            let _ = slint::quit_event_loop();
            return;
        }
        for m in &movers {
            act(m);
        }
    });
    slint::run_event_loop().expect("event loop");
    drop(timer);
    ok.get()
}

fn wait(limit: Duration, done: impl Fn() -> bool + 'static) -> bool {
    run_until(&[], limit, done)
}

fn prompt(c: &Ctl) -> Option<(String, String)> {
    c.shared.lock().unwrap().left.prompt.as_ref().map(hostleft::prompt_text)
}

fn is_host(c: &Ctl) -> bool {
    c.shared.lock().unwrap().net.as_ref().is_some_and(|n| n.is_host())
}

fn seated_guest(c: &Ctl, seat: Seat) -> bool {
    matches!(c.shared.lock().unwrap().net.as_ref().map(|n| &n.role), Some(Role::Guest(g)) if g.connected && g.seat == Some(seat))
}

fn board(c: &Ctl) -> Option<(i64, Phase)> {
    c.shared.lock().unwrap().game.as_ref().map(|g| (g.board.board_number, g.phase))
}

fn guest_seats(c: &Ctl) -> Vec<Seat> {
    match c.shared.lock().unwrap().net.as_ref().map(|n| &n.role) {
        Some(Role::Host(h)) => h.table.server.guest_seats(),
        _ => vec![],
    }
}

fn rows(c: &Ctl) -> usize {
    c.shared.lock().unwrap().table.rows.len()
}

struct P {
    ctl: Ctl,
    win: MainWindow,
    ad: Rc<slint::platform::software_renderer::MinimalSoftwareWindow>,
    name: &'static str,
}

const SIZE: (u32, u32) = (1280, 820);

fn shot(p: &P, out: &PathBuf, file: &str, fails: &mut Vec<String>) {
    p.ctl.show();
    match headless::render_png(&p.ad, SIZE.0, SIZE.1, &out.join(file)) {
        Ok(()) => println!("ok   picture {file}"),
        Err(e) => fails.push(format!("picture {file}: {e}")),
    }
}

fn table(h: &P, hs: Seat, guests: &[(&P, Seat)], port: u16, fails: &mut Vec<String>, label: &str) {
    h.ctl.net_host_with(h.name, hs, port, "", vec![], false);
    for (g, seat) in guests {
        g.ctl.net_join_seat(g.name, "127.0.0.1", port, "", Some(*seat));
    }
    let gs: Vec<(Ctl, Seat)> = guests.iter().map(|(g, s)| (g.ctl.clone(), *s)).collect();
    let ok = wait(Duration::from_secs(15), move || gs.iter().all(|(c, s)| seated_guest(c, *s)));
    check(ok, &format!("({label}) every guest is seated"), fails);
    h.ctl.room_start();
    let gs: Vec<Ctl> = guests.iter().map(|(g, _)| g.ctl.clone()).collect();
    let ok = wait(Duration::from_secs(15), move || gs.iter().all(|c| board(c).is_some_and(|b| b.1 == Phase::Bidding)));
    check(ok, &format!("({label}) every guest has the first board"), fails);
}

fn leave_all(ps: &[&P]) {
    for p in ps {
        p.ctl.net_leave_quiet();
        p.ctl.close_lobby();
        p.ctl.shared.lock().unwrap().left = Default::default();
    }
    wait(Duration::from_millis(300), || false);
}

fn main() {
    biq_ui::testenv::isolate();
    let out = biq_ui::testenv::real_home().join("sgw/out/bridge-left-1214");
    std::fs::create_dir_all(&out).unwrap();
    unsafe {
        std::env::set_var("BIQ_NO_CLOSED_ROOM", "1");
        std::env::set_var("BIQ_LAN", "0");
        std::env::set_var("BIQ_TRICK_PAUSE_MS", "0");
        std::env::set_var("IQ_LLM_KEEP_WARM", "0");
        std::env::set_var("IQ_LLM_BASE_URL", biq_ui::fake_llm::DEAD_URL);
        std::env::set_var("BIQ_RETRY_SECONDS", "1.5");
        std::env::set_var("BIQ_RETRY_MS", "250");
        std::env::set_var("BIQ_TAKEOVER_MS", "2500");
        std::env::set_var("BIQ_TAKEOVER_GATHER_MS", "2500");
    }
    let mut fails: Vec<String> = vec![];
    let _main = headless::install(SIZE.0, SIZE.1);
    let env = paths::find_env().expect("the game data");
    let mut ps: Vec<P> = vec![];
    for (i, name) in ["Ann", "Bob", "Cy", "Dee"].into_iter().enumerate() {
        headless::separate_next();
        let win = MainWindow::new().expect("window");
        let ad = headless::extra_window(i).expect("a window of its own");
        ad.set_size(slint::PhysicalSize::new(SIZE.0, SIZE.1));
        win.show().expect("show");
        let ctl = Ctl::new(&win, Ok(env.clone()), 5);
        ctl.start();
        ctl.shared.lock().unwrap().me_name = name.to_string();
        ps.push(P { ctl, win, ad, name });
    }
    let (ann, bob, cy, dee) = (&ps[0], &ps[1], &ps[2], &ps[3]);

    let port = free_port();
    table(ann, NORTH, &[(bob, EAST), (cy, SOUTH), (dee, WEST)], port, &mut fails, "A");
    let movers = vec![ann.ctl.clone(), bob.ctl.clone(), cy.ctl.clone(), dee.ctl.clone()];
    let c = cy.ctl.clone();
    run_until(&movers[..1], Duration::from_secs(1), || false);
    let _ = c;
    let b1 = board(&bob.ctl).map(|b| b.0).unwrap_or(-1);
    check(board(&bob.ctl).is_some_and(|b| b.1 == Phase::Bidding), "(A) the board is in its auction", &mut fails);
    ann.ctl.net_leave_quiet();
    let gs = vec![bob.ctl.clone(), cy.ctl.clone(), dee.ctl.clone()];
    let g2 = gs.clone();
    let told = wait(Duration::from_secs(5), move || g2.iter().all(|c| prompt(c).is_some()));
    check(told, "(A) every guest is told at once", &mut fails);
    for p in [bob, cy, dee] {
        let (title, text) = prompt(&p.ctl).unwrap_or_default();
        check(title == "Ann has left the table", &format!("(A) {}: the title names who left: {title}", p.name), &mut fails);
        check(text.contains("Ann (North), who was running this table, left at ") && text.contains(&format!("during the auction of board {b1}")), &format!("(A) {}: who and when: {text}", p.name), &mut fails);
        check(text.contains(&format!("Board {b1} cannot be finished")) && text.contains("is not scored and does not count in the match"), &format!("(A) {}: the board is thrown away, plainly said", p.name), &mut fails);
        check(text.contains("Continue with computer players: the computer plays North from now on.") && text.contains("Quit to the menu"), &format!("(A) {}: both choices explained", p.name), &mut fails);
        check(board(&p.ctl).is_none(), &format!("(A) {}: the unfinished board is off the table", p.name), &mut fails);
    }
    let b = bob.ctl.clone();
    let took = wait(Duration::from_secs(10), move || is_host(&b));
    check(took, "(A) East (Bob), the first heir, runs the table now", &mut fails);
    let b = bob.ctl.clone();
    let back = wait(Duration::from_secs(10), move || {
        let mut g = guest_seats(&b);
        g.sort_unstable();
        g == vec![SOUTH, WEST]
    });
    check(back, "(A) South and West sit down at Bob's table again", &mut fails);
    check(prompt(&bob.ctl).is_some_and(|p| p.1.contains("You now run the table")), "(A) Bob's offer says Bob runs the table", &mut fails);
    check(prompt(&cy.ctl).is_some_and(|p| p.1.contains("Bob (East) now runs the table")), "(A) Cy's offer says Bob runs the table", &mut fails);
    shot(bob, &out, "host_left_new_host_bob.png", &mut fails);
    shot(cy, &out, "host_left_guest_cy.png", &mut fails);
    headless::press(&cy.win, "\u{F703}");
    check(cy.win.get_lp_focus() == 1, "(A) keyboard: Right frames Quit", &mut fails);
    shot(cy, &out, "host_left_guest_cy_quit_framed.png", &mut fails);
    headless::press(&cy.win, "\u{F702}");
    check(cy.win.get_lp_focus() == 0, "(A) keyboard: Left frames Continue", &mut fails);
    headless::press(&cy.win, "\u{1b}");
    check(prompt(&cy.ctl).is_some(), "(A) keyboard: Escape does not quit by accident", &mut fails);
    headless::press(&cy.win, "\n");
    check(prompt(&cy.ctl).is_none() && cy.ctl.shared.lock().unwrap().net.is_some(), "(A) keyboard: Enter continues", &mut fails);
    dee.ctl.pad_attach("p1");
    dee.ctl.show();
    let pad = |c: &Ctl, n: &str| c.pad_event(PadEvent { pad: "p1".into(), name: n.into(), repeat: false }, Instant::now());
    pad(&dee.ctl, "right");
    check(dee.win.get_lp_focus() == 1, "(A) pad: the d-pad frames Quit", &mut fails);
    dee.ctl.show();
    check(dee.win.get_pad_keys().iter().any(|k| k.text.contains("Quit to the menu")), "(A) pad: the key bar says A quits", &mut fails);
    shot(dee, &out, "host_left_guest_dee_pad.png", &mut fails);
    pad(&dee.ctl, "left");
    pad(&dee.ctl, "a");
    check(prompt(&dee.ctl).is_none() && dee.ctl.shared.lock().unwrap().net.is_some(), "(A) pad: A continues", &mut fails);
    bob.ctl.left_choose(true);
    let (b, c, d) = (bob.ctl.clone(), cy.ctl.clone(), dee.ctl.clone());
    let next = b1 + 1;
    let dealt = wait(Duration::from_secs(15), move || [&b, &c, &d].iter().all(|x| board(x).is_some_and(|y| y.0 == next)));
    check(dealt, &format!("(A) Bob deals board {next} to everyone who stayed"), &mut fails);
    {
        let s = bob.ctl.shared.lock().unwrap();
        let who = s.net.as_ref().map(|n| n.who()).unwrap_or_default();
        check(who[NORTH as usize].is_empty() && who[EAST as usize] == "Bob", &format!("(A) the computer plays North at Bob's table ({who:?})"), &mut fails);
    }
    check(!cy.ctl.shared.lock().unwrap().left.notes_for(next).is_empty(), "(A) the next board's notes say the host left", &mut fails);
    let b = bob.ctl.clone();
    let moved = run_until(&movers[1..], Duration::from_secs(60), move || board(&b).is_some_and(|x| x.1 == Phase::Play) && b.shared.lock().unwrap().game.as_ref().is_some_and(|g| !g.board.tricks.is_empty() || g.board.current_trick.as_ref().is_some_and(|t| t.cards.len() >= 2)));
    check(moved, "(A) the auction and the play go on with the computer at North", &mut fails);

    let b2 = board(&cy.ctl).map(|x| x.0).unwrap_or(-1);
    bob.ctl.net_leave_quiet();
    let (c, d) = (cy.ctl.clone(), dee.ctl.clone());
    let told = wait(Duration::from_secs(5), move || prompt(&c).is_some() && prompt(&d).is_some());
    check(told, "(B) both guests are told Bob left", &mut fails);
    let text = prompt(&dee.ctl).map(|p| p.1).unwrap_or_default();
    check(text.contains(&format!("during the play of board {b2}")) && text.contains(&format!("Board {b2} cannot be finished")), &format!("(B) mid-play: {text}"), &mut fails);
    check(text.contains("Cy (South) now runs the table"), "(B) Dee is told Cy (South) runs the table", &mut fails);
    shot(dee, &out, "host_left_mid_play_dee.png", &mut fails);
    dee.ctl.left_choose(false);
    {
        let s = dee.ctl.shared.lock().unwrap();
        check(s.net.is_none(), "(B) Dee's quit ends Dee's own session", &mut fails);
        check(s.lobby.is_some(), "(B) ... and opens the menu", &mut fails);
    }
    cy.ctl.left_choose(true);
    let c = cy.ctl.clone();
    let alone = wait(Duration::from_secs(15), move || is_host(&c) && board(&c).is_some_and(|x| x.0 == b2 + 1));
    check(alone, "(B) Cy continues alone: Cy runs the table and deals the next board", &mut fails);
    check(guest_seats(&cy.ctl).is_empty(), "(B) nobody else is at Cy's table (single player)", &mut fails);
    let c = cy.ctl.clone();
    let goes = run_until(&[cy.ctl.clone()], Duration::from_secs(90), move || c.shared.lock().unwrap().game.as_ref().is_some_and(|g| g.board.auction.len() >= 2 || g.phase != Phase::Bidding));
    check(goes, "(B) the computer bids the other three seats", &mut fails);
    leave_all(&[ann, bob, cy, dee]);

    let port = free_port();
    table(ann, NORTH, &[(bob, EAST), (cy, SOUTH), (dee, WEST)], port, &mut fails, "C");
    let all = vec![ann.ctl.clone(), bob.ctl.clone(), cy.ctl.clone(), dee.ctl.clone()];
    let a2 = all.clone();
    let done = run_until(&all, Duration::from_secs(90), move || a2.iter().all(|c| board(c).is_some_and(|b| b.1 == Phase::Done)));
    check(done, "(C) the four people play the first board to its end", &mut fails);
    let c1 = board(&cy.ctl).map(|b| b.0).unwrap_or(-1);
    let r = cy.ctl.clone();
    wait(Duration::from_secs(5), move || rows(&r) > 0);
    let rows_before = rows(&cy.ctl);
    check(rows_before > 0, &format!("(C) Cy's score table has the board ({rows_before} rows)"), &mut fails);
    ann.ctl.net_leave_quiet();
    let c = cy.ctl.clone();
    wait(Duration::from_secs(5), move || prompt(&c).is_some());
    let text = prompt(&cy.ctl).map(|p| p.1).unwrap_or_default();
    check(text.contains(&format!("after board {c1} was finished")) && !text.contains("cannot be finished"), &format!("(C) a finished board keeps its score: {text}"), &mut fails);
    check(board(&cy.ctl).is_some_and(|b| b.1 == Phase::Done), "(C) the finished board stays on the table", &mut fails);
    for p in [bob, cy, dee] {
        p.ctl.left_choose(true);
    }
    let (b, c, d) = (bob.ctl.clone(), cy.ctl.clone(), dee.ctl.clone());
    let dealt = wait(Duration::from_secs(20), move || [&b, &c, &d].iter().all(|x| board(x).is_some_and(|y| y.0 == c1 + 1)));
    check(dealt, &format!("(C) Bob deals board {} after the votes were spent", c1 + 1), &mut fails);
    wait(Duration::from_millis(500), || false);
    check(rows(&cy.ctl) == rows_before, &format!("(C) Cy's score table is kept ({} rows)", rows(&cy.ctl)), &mut fails);
    check(rows(&bob.ctl) >= rows_before, "(C) Bob's score table is kept too", &mut fails);

    let movers = vec![bob.ctl.clone(), cy.ctl.clone(), dee.ctl.clone()];
    let b = bob.ctl.clone();
    let playing = run_until(&movers, Duration::from_secs(60), move || b.shared.lock().unwrap().game.as_ref().is_some_and(|g| g.phase == Phase::Play && g.board.current_trick.as_ref().is_some_and(|t| !t.cards.is_empty())));
    check(playing, "(D) the board is in play", &mut fails);
    let d2 = board(&bob.ctl).map(|x| x.0).unwrap_or(-1);
    dee.ctl.net_leave_quiet();
    let (b, c) = (bob.ctl.clone(), cy.ctl.clone());
    let told = wait(Duration::from_secs(5), move || prompt(&b).is_some() && prompt(&c).is_some());
    check(told, "(D) the host and the other guest are told at once", &mut fails);
    let (title, text) = prompt(&bob.ctl).unwrap_or_default();
    check(title == "Dee has left the table" && text.contains(&format!("Board {d2} goes on and is scored as usual")), &format!("(D) the host's offer: {title} / {text}"), &mut fails);
    check(text.contains("the table closes on this computer"), "(D) the host's Quit says the table closes for it and the others go on", &mut fails);
    check(prompt(&cy.ctl).is_some_and(|p| p.1.contains("Dee (West)") && p.1.contains("goes on")), "(D) the other guest's offer", &mut fails);
    check(board(&bob.ctl).is_some_and(|x| x.0 == d2 && x.1 == Phase::Play), "(D) the board is still on", &mut fails);
    shot(bob, &out, "guest_left_host_bob.png", &mut fails);
    bob.ctl.left_choose(true);
    cy.ctl.left_choose(true);
    let (b, c) = (bob.ctl.clone(), cy.ctl.clone());
    let finished = run_until(&[bob.ctl.clone(), cy.ctl.clone()], Duration::from_secs(180), move || board(&b).is_some_and(|x| x.0 == d2 && x.1 == Phase::Done) && board(&c).is_some_and(|x| x.0 == d2 && x.1 == Phase::Done));
    check(finished, "(D) the computer plays West and the board is finished", &mut fails);
    if !finished {
        for p in [bob, cy] {
            let s = p.ctl.shared.lock().unwrap();
            let turn = match s.net.as_ref().map(|n| &n.role) {
                Some(Role::Host(h)) => format!("host turn {:?} controller {:?}", h.table.turn(), h.table.controller()),
                Some(Role::Guest(g)) => format!("guest turn {:?} known {:?}", g.table.turn(), g.table.known),
                None => "no net".into(),
            };
            let g = s.game.as_ref();
            println!("     {}: phase {:?} to_act {:?} actor {:?} tricks {:?} cur {:?} thinking {} {turn} status {:?}", p.name, g.map(|g| g.phase), g.map(|g| g.to_act), g.map(|g| g.actor()), g.map(|g| g.board.tricks.len()), g.and_then(|g| g.board.current_trick.as_ref().map(|t| t.cards.len())), s.note.thinking, s.note.status);
        }
    }
    {
        let s = bob.ctl.shared.lock().unwrap();
        match biq_ui::annotate_ui::facts_of(&s) {
            Some(f) => {
                check(f.table_notes.iter().any(|n| n.contains("Dee (West) left at ") && n.contains("The computer played West from then on.")), &format!("(D) the annotated board says who left and when: {:?}", f.table_notes), &mut fails);
                check(biq_ui::annotate::head_texts(&f).iter().any(|t| t.starts_with("At the table: ") && t.contains("Dee (West) left")), "(D) ... in the PBN commentary", &mut fails);
                let pdf = biq_ui::annotate_pdf::report(&f).to_bytes();
                check(!pdf.is_empty(), "(D) ... and the PDF is written with it", &mut fails);
            }
            None => check(false, "(D) the finished board has its facts", &mut fails),
        }
    }
    dee.ctl.close_lobby();
    dee.ctl.net_join_seat("Dee", "127.0.0.1", port, "", Some(WEST));
    let d = dee.ctl.clone();
    let rejoined = wait(Duration::from_secs(10), move || seated_guest(&d, WEST));
    check(rejoined, "(D) Dee joins again and has West back", &mut fails);
    let b = bob.ctl.clone();
    wait(Duration::from_secs(2), move || b.shared.lock().unwrap().note.hint.contains("joined again"));
    check(bob.ctl.shared.lock().unwrap().note.hint.contains("Dee joined again"), "(D) the host says Dee is back", &mut fails);

    {
        let mut s = dee.ctl.shared.lock().unwrap();
        if let Some(n) = s.net.take() {
            if let Role::Guest(g) = &n.role {
                g.guest.drop_connection();
            }
        }
    }
    let b = bob.ctl.clone();
    wait(Duration::from_millis(600), move || prompt(&b).is_some());
    check(prompt(&bob.ctl).is_none(), "(E) within the reconnect allowance there is no offer yet", &mut fails);
    let b = bob.ctl.clone();
    let told = wait(Duration::from_secs(6), move || prompt(&b).is_some());
    check(told, "(E) after the allowance the host gets the offer", &mut fails);
    check(prompt(&bob.ctl).is_some_and(|p| p.1.contains("lost the connection") && p.1.contains("did not come back within")), "(E) ... saying the connection was lost", &mut fails);
    bob.ctl.left_choose(true);
    let _ = cy.ctl.shared.lock().unwrap().left.prompt.take();
    leave_all(&[ann, bob, cy, dee]);

    let port = free_port();
    table(ann, NORTH, &[(bob, EAST), (cy, SOUTH), (dee, WEST)], port, &mut fails, "F");
    let gone = ann.ctl.shared.lock().unwrap().net.take();
    if let Some(n) = gone.as_ref() {
        if let Role::Host(h) = &n.role {
            h.table.server.vanish();
        }
    }
    drop(gone);
    let gs = vec![bob.ctl.clone(), cy.ctl.clone(), dee.ctl.clone()];
    let g2 = gs.clone();
    let told = wait(Duration::from_secs(12), move || g2.iter().all(|c| prompt(c).is_some()));
    check(told, "(F) after the reconnect allowance every guest gets the offer", &mut fails);
    for p in [bob, cy, dee] {
        check(prompt(&p.ctl).is_some_and(|x| x.1.contains("Ann (North), who was running this table, lost the connection")), &format!("(F) {}: the host lost the connection", p.name), &mut fails);
    }
    for p in [bob, cy, dee] {
        p.ctl.left_choose(true);
    }
    let (b, c, d) = (bob.ctl.clone(), cy.ctl.clone(), dee.ctl.clone());
    let on = wait(Duration::from_secs(20), move || is_host(&b) && [&c, &d].iter().all(|x| board(x).is_some_and(|y| y.1 == Phase::Bidding)) && board(&b).is_some());
    check(on, "(F) Bob runs the table and the others have its first board", &mut fails);
    let _ = GuestEvent::HostLeft;
    leave_all(&[ann, bob, cy, dee]);

    for p in &ps {
        p.ctl.shutdown();
    }
    println!("{} failures", fails.len());
    for f in &fails {
        println!("  FAIL {f}");
    }
    biq_core::game::exit_clean(if fails.is_empty() { 0 } else { 1 });
}
