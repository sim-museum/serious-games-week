// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use std::cell::RefCell;
use std::path::PathBuf;
use std::rc::Rc;
use std::time::{Duration, Instant};

use poker_ui::{App, MainWindow};
use slint::platform::{Key, WindowEvent};
use slint::{ComponentHandle, LogicalSize, SharedString};

fn home() -> PathBuf {
    static HOME: std::sync::OnceLock<PathBuf> = std::sync::OnceLock::new();
    HOME.get_or_init(|| {
        let dir = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("pui_match_pdf_{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        unsafe {
            iq_common::test_support::isolate_home(&dir);
            std::env::set_var("SGW_PLAYER_DIR", dir.join("player"));
            std::env::set_var("SGW_OFF", "1");
            std::env::set_var("SGW_LLM", "none");
            std::env::set_var("IQ_LLM_KEEP_WARM", "0");
            std::env::set_var("POKER_NO_OPEN", "1");
            std::env::set_var("POKERIQ_SEED", "5");
        }
        i_slint_backend_testing::init_no_event_loop();
        dir
    })
    .clone()
}

fn pdfs() -> Vec<PathBuf> {
    let d = home().join("player").join("Poker");
    let mut v: Vec<PathBuf> = std::fs::read_dir(&d).map(|r| r.filter_map(|e| e.ok().map(|e| e.path())).filter(|p| p.extension().is_some_and(|x| x == "pdf")).collect()).unwrap_or_default();
    v.sort();
    v
}

struct Rig {
    win: MainWindow,
    st: Rc<RefCell<App>>,
}

impl Rig {
    fn new(seed: u128) -> Rig {
        home();
        let (win, st) = poker_ui::build_seeded(seed);
        win.window().set_size(LogicalSize::new(1800.0, 1000.0));
        win.show().unwrap();
        Rig { win, st }
    }
    fn key(&self, text: &str) {
        let t: SharedString = text.into();
        self.win.window().dispatch_event(WindowEvent::KeyPressed { text: t.clone() });
        self.win.window().dispatch_event(WindowEvent::KeyReleased { text: t });
    }
    fn named(&self, k: Key) {
        self.key(&String::from(char::from(k)));
    }
    fn ctrl(&self, text: &str) {
        let typing = self.win.get_typing();
        self.win.invoke_key(text.into(), true, false, false, false, false, typing);
    }
    fn tick(&self) {
        i_slint_backend_testing::mock_elapsed_time(Duration::from_millis(100));
        slint::platform::update_timers_and_animations();
    }
    fn hands(&self, n: usize) {
        for _ in 0..n {
            let before = self.st.borrow().match_pdf.rec.hands.len();
            self.key("n");
            for _ in 0..2000 {
                if self.st.borrow().match_pdf.rec.hands.len() > before && !self.st.borrow().in_hand {
                    break;
                }
                if self.st.borrow().confirm.is_some() {
                    self.named(Key::Return);
                } else if self.st.borrow().hero_turn() {
                    self.key(" ");
                } else {
                    self.tick();
                }
            }
            let a = self.st.borrow();
            assert!(a.match_pdf.rec.hands.len() > before, "a hand was not recorded: in hand {}, hand {}, message {:?}, hero turn {}, bot turn {}, typing {}", a.in_hand, a.snap.hand_number, a.message, a.hero_turn(), a.bot_turn(), self.win.get_typing());
        }
    }
}

fn the_hand_summary_saves_the_match_pdf_and_opens_its_folder() {
    let r = Rig::new(20261211);
    r.hands(3);
    assert_eq!(r.st.borrow().match_pdf.rec.hands.len(), 3);
    let before = pdfs().len();
    r.key("h");
    poker_ui::sync(&r.win, &r.st);
    assert!(r.win.get_summary_open());
    assert!(!r.win.get_pdf_saved(), "no Open folder before a save");
    r.key("p");
    let after = pdfs();
    assert_eq!(after.len(), before + 1, "P saved the PDF: {}", r.st.borrow().message);
    let path = after.iter().find(|p| p.file_name().unwrap().to_string_lossy().ends_with("_match.pdf")).unwrap().clone();
    let name = path.file_name().unwrap().to_string_lossy().to_string();
    assert!(name.starts_with("poker_") && name.len() == "poker_20261211_220507_match.pdf".len(), "{name}");
    let msg = r.st.borrow().message.clone();
    assert!(msg.starts_with("Match PDF saved: ") && msg.contains(&path.display().to_string()), "the full path in the status line: {msg}");
    let bytes = std::fs::read(&path).unwrap();
    let s = iq_report::check::check(&bytes).expect("a valid PDF");
    let all: String = (0..s.pages).map(|p| s.page_text(p)).collect();
    assert!(all.contains("Poker match report") && all.contains("Statistics for the whole match") && all.contains("All hands"));
    assert!(r.win.get_pdf_saved() && r.win.get_summary_open());
    r.key("o");
    assert_eq!(r.st.borrow().match_pdf.opened.as_deref(), Some(home().join("player").join("Poker").as_path()));
    r.named(Key::Escape);
    r.hands(1);
    r.ctrl("e");
    assert_eq!(r.st.borrow().match_pdf.rec.saved_hands, 4);
    let before = pdfs();
    r.ctrl("e");
    let after = pdfs();
    assert_eq!(after.len(), before.len() + 1, "the second save is a new file: {}", r.st.borrow().message);
    let new: Vec<_> = after.iter().filter(|p| !before.contains(p)).collect();
    assert!(r.st.borrow().message.contains(&new[0].display().to_string()));
    let taken = new[0].file_name().unwrap().to_string_lossy().to_string();
    let next = poker::match_pdf::free_path(&home().join("player").join("Poker"), &taken);
    assert!(!next.exists() && next.file_name().unwrap().to_string_lossy() == taken.replace(".pdf", "_2.pdf"), "a taken name gets _2: {}", next.display());
    let n = pdfs().len();
    assert!(r.st.borrow_mut().request_exit(), "the table closes at once");
    assert_eq!(pdfs().len(), n, "everything was saved already");
    r.st.borrow_mut().match_pdf.quit = false;
    r.st.borrow_mut().new_game();
    assert!(r.st.borrow().match_pdf.rec.hands.is_empty());
    assert_eq!(pdfs().len(), n);
    r.hands(1);
    if r.win.get_typing() {
        r.named(Key::Escape);
    }
    r.st.borrow_mut().new_game();
    let after = pdfs();
    assert_eq!(after.len(), n + 1, "New Game saved the match: {}", r.st.borrow().message);
    let msg = r.st.borrow().message.clone();
    assert!(after.iter().any(|p| msg.contains(&p.display().to_string())) && msg.contains("Game reset!"), "{msg}");
    assert!(r.st.borrow().match_pdf.rec.hands.is_empty());
}

fn closing_the_table_saves_the_match_pdf_without_a_question() {
    let r = Rig::new(7);
    let before = pdfs().len();
    r.ctrl("q");
    assert!(!r.win.get_typing() && r.st.borrow().match_pdf.quit, "no hand played: the table closes");
    assert_eq!(pdfs().len(), before);
    let r = Rig::new(8);
    r.hands(1);
    let before = pdfs();
    if r.win.get_typing() {
        r.named(Key::Escape);
    }
    r.ctrl("q");
    poker_ui::sync(&r.win, &r.st);
    assert!(r.st.borrow().match_pdf.quit && !r.win.get_typing(), "Ctrl+Q: closed without a question");
    let after = pdfs();
    assert_eq!(after.len(), before.len() + 1, "Ctrl+Q saved the match: {}", r.st.borrow().message);
    let new = after.iter().find(|p| !before.contains(p)).unwrap();
    assert!(r.st.borrow().message.contains(&new.display().to_string()), "{}", r.st.borrow().message);
    assert_eq!(r.st.borrow().match_pdf.rec.saved_hands, 1);
    let r = Rig::new(9);
    r.hands(2);
    let before = pdfs().len();
    r.win.window().dispatch_event(WindowEvent::CloseRequested);
    poker_ui::sync(&r.win, &r.st);
    assert!(r.st.borrow().match_pdf.quit && !r.win.get_typing(), "the close button closes without a question");
    assert_eq!(pdfs().len(), before + 1);
    assert_eq!(r.st.borrow().match_pdf.rec.saved_hands, 2);
    let r = Rig::new(10);
    r.hands(1);
    let before = pdfs().len();
    r.win.invoke_menu_activated(100);
    assert!(r.st.borrow().match_pdf.quit, "File > Exit closes");
    assert_eq!(pdfs().len(), before + 1, "File > Exit saved the match");
    let r = Rig::new(11);
    r.win.invoke_open_prefs();
    assert!(r.win.get_prefs_auto_pdf(), "on by default");
    r.win.set_prefs_auto_pdf(false);
    r.win.invoke_prefs_save();
    assert!(!r.st.borrow().auto_match_pdf);
    r.hands(1);
    if r.win.get_typing() {
        r.named(Key::Escape);
    }
    let before = pdfs().len();
    r.st.borrow_mut().new_game();
    r.hands(1);
    if r.win.get_typing() {
        r.named(Key::Escape);
    }
    r.ctrl("q");
    assert!(r.st.borrow().match_pdf.quit, "closed");
    assert_eq!(pdfs().len(), before, "the setting off: New Game and closing saved nothing");
    let r = Rig::new(12);
    r.st.borrow_mut().auto_match_pdf = false;
    r.hands(1);
    if r.win.get_typing() {
        r.named(Key::Escape);
    }
    r.ctrl("e");
    assert_eq!(pdfs().len(), before + 1, "Ctrl+E saves with the setting off: {}", r.st.borrow().message);
}

#[test]
fn the_match_pdf_from_the_window() {
    the_hand_summary_saves_the_match_pdf_and_opens_its_folder();
    closing_the_table_saves_the_match_pdf_without_a_question();
    a_guests_match_pdf_holds_only_what_the_guest_saw();
}

fn a_guests_match_pdf_holds_only_what_the_guest_saw() {
    home();
    let mut host = App::new(31);
    host.think_ms = 0;
    host.lan_beacon = false;
    let port = std::net::TcpListener::bind("127.0.0.1:0").unwrap().local_addr().unwrap().port();
    host.open_lobby(Some("host"));
    host.lobby.as_mut().unwrap().without_setup();
    {
        let l = host.lobby.as_mut().unwrap();
        l.set_port(&port.to_string());
        l.set_name(0, "Ann");
        l.set_colour(0, 0);
        let net = l.choices("host").iter().position(|c| c.kind == "net").expect("a network choice");
        l.set_who(1, net);
    }
    host.lobby_finish();
    assert!(host.sess_server_running(), "{}", host.message);
    let port = host.sess_server_port();
    let (win, st) = poker_ui::build_seeded(32);
    win.window().set_size(LogicalSize::new(1800.0, 1000.0));
    win.show().unwrap();
    {
        let mut g = st.borrow_mut();
        g.think_ms = 0;
        g.lan_beacon = false;
        g.open_lobby(Some("join"));
        g.lobby.as_mut().unwrap().without_setup();
        let l = g.lobby.as_mut().unwrap();
        l.set_address(&format!("127.0.0.1:{port}"));
        l.set_join_name("Gus");
        l.set_join_colour(1);
    }
    st.borrow_mut().lobby_finish();
    let pump = |host: &mut App, n: usize| {
        for _ in 0..n {
            host.pump_net();
            st.borrow_mut().pump_net();
            std::thread::sleep(Duration::from_millis(2));
        }
    };
    let t0 = Instant::now();
    while !st.borrow().is_guest() {
        pump(&mut host, 1);
        assert!(t0.elapsed() < Duration::from_secs(20), "never seated: {}", st.borrow().message);
    }
    pump(&mut host, 20);
    let seat = st.borrow().guest.as_ref().unwrap().my_seat().unwrap();
    let mut real: Vec<(i64, Vec<Vec<String>>, Vec<bool>)> = vec![];
    let mut last = 0;
    while real.len() < 4 {
        assert!(t0.elapsed() < Duration::from_secs(240), "stuck after {} hands: {}", real.len(), host.message);
        pump(&mut host, 1);
        {
            let mut g = st.borrow_mut();
            if g.hero_turn() {
                let n = g.snap.hand_number;
                if n % 2 == 0 && g.snap.street() == "Preflop" && g.snap.to_call(poker_ui::session::HERO) > 0 {
                    g.fold();
                } else {
                    g.primary();
                }
            }
        }
        if host.hero_turn() {
            if host.snap.to_call(poker_ui::session::HERO) > 0 {
                host.fold();
            } else {
                host.primary();
            }
        } else if host.bot_turn() {
            host.bot_go();
        }
        let (g_in, g_hand) = {
            let g = st.borrow();
            (g.in_hand, g.snap.hand_number)
        };
        if host.in_hand || g_in || host.snap.hand_number != g_hand {
            continue;
        }
        if host.snap.hand_number > last && host.snap.hand_number >= 1 {
            last = host.snap.hand_number;
            pump(&mut host, 40);
            let w = host.window();
            real.push((last, w.g.players.iter().map(|p| p.hand.iter().map(|c| c.to_string()).collect()).collect(), w.g.players.iter().map(|p| p.active).collect()));
        }
        if st.borrow().new_hand_enabled() {
            st.borrow_mut().new_hand();
        }
        if host.new_hand_enabled() {
            host.new_hand();
        }
    }
    pump(&mut host, 40);
    assert!(st.borrow_mut().save_match_pdf(), "the guest saved: {}", st.borrow().message);
    let g = st.borrow();
    let rec = &g.match_pdf.rec;
    assert!(rec.hands.len() >= 4, "the guest recorded {} hands", rec.hands.len());
    let mut hidden = 0;
    for h in &rec.hands {
        let Some((_, cards, active)) = real.iter().find(|(n, _, _)| *n == h.number) else { continue };
        assert_eq!(h.viewer, seat);
        let showdown = active.iter().filter(|a| **a).count() > 1;
        for (i, s) in h.seats.iter().enumerate() {
            let have: Vec<String> = s.cards.iter().map(|c| c.to_string()).collect();
            if i == seat || (showdown && active[i]) {
                assert_eq!(&have, &cards[i], "hand {}: seat {i}", h.number);
            } else {
                assert!(have.is_empty(), "hand {}: seat {i}'s unshown cards {:?} are in the guest's record", h.number, cards[i]);
                hidden += !cards[i].is_empty() as usize;
            }
        }
        for t in [&h.story, &h.review] {
            for (i, cs) in cards.iter().enumerate() {
                if i != seat && !(showdown && active[i]) && cs.len() == 2 {
                    assert!(!t.contains(&format!("{} {}", cs[0], cs[1])), "hand {}: seat {i}'s hidden hand in the guest's text", h.number);
                }
            }
        }
    }
    assert!(hidden >= 4, "hidden hands to keep out: {hidden}");
    let path = g.match_pdf.dir.clone().unwrap();
    assert!(g.message.contains(&path.display().to_string()));
    drop(g);
    host.leave_network();
    st.borrow_mut().leave_network();
}
