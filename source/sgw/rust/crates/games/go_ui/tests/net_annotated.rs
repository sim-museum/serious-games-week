// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use go::annotated::Describer;
use go::sgf::{Colour, Move};
use go_ui::{App, MainWindow};
use iq_llm::Request;
use serde_json::{json, Value};
use slint::{ComponentHandle, LogicalSize};
use std::cell::RefCell;
use std::path::Path;
use std::rc::Rc;
use std::sync::Arc;
use std::time::{Duration, Instant};

struct Stub;
impl Describer for Stub {
    fn ask(&self, _req: &Request) -> Result<Value, String> {
        Ok(json!({"idea": "Black takes the corner at Q16 and White answers at D16 in another corner."}))
    }
    fn model_id(&self) -> String {
        "stub".into()
    }
    fn writer(&self) -> String {
        "online model".into()
    }
}

type Side = (MainWindow, Rc<RefCell<App>>);

fn side() -> Side {
    let (win, st) = go_ui::build();
    {
        let mut a = st.borrow_mut();
        a.engine_allowed = false;
        a.cfg.path = None;
        a.annot.auto = true;
        a.annot.describer = Some(Arc::new(Stub));
    }
    win.window().set_size(LogicalSize::new(1600.0, 960.0));
    win.show().unwrap();
    (win, st)
}

fn pump(sides: &[&Side], secs: f64, until: impl Fn() -> bool) -> bool {
    let t0 = Instant::now();
    while t0.elapsed().as_secs_f64() < secs {
        for s in sides {
            go_ui::tick(&s.0, &s.1);
        }
        if until() {
            return true;
        }
        std::thread::sleep(Duration::from_millis(20));
    }
    until()
}

fn analyse(a: &mut App, id: usize, lead: f64, pv: &[&str]) {
    let wr = 1.0 / (1.0 + (-lead / 5.0).exp());
    let mut aj = json!({"rootInfo": {"scoreLead": lead, "winrate": wr, "visits": 100},
        "moveInfos": [{"move": pv[0], "pv": pv, "scoreLead": lead, "winrate": wr, "order": 0, "visits": 80}]});
    a.game.tree.set_analysis(id, &mut aj, None, false, false, false).unwrap();
}

fn listing(dir: &Path) -> Vec<String> {
    let mut v: Vec<String> = std::fs::read_dir(dir).map(|r| r.flatten().map(|e| e.file_name().to_string_lossy().into_owned()).collect()).unwrap_or_default();
    v.sort();
    v
}

fn depth(a: &App) -> usize {
    a.game.tree.nodes_from_root(a.game.current).len() - 1
}

fn one(files: &[String], part: &str, ext: &str) -> String {
    let f: Vec<&String> = files.iter().filter(|f| f.contains(part) && f.ends_with(ext)).collect();
    assert_eq!(f.len(), 1, "one {part} {ext}: {files:?}");
    f[0].clone()
}

fn pdf_text(path: &Path) -> String {
    let pdf = std::fs::read(path).unwrap();
    let s = iq_report::check::check(&pdf).expect("a valid PDF");
    (0..s.pages).map(|p| s.page_text(p)).collect()
}

#[test]
fn both_computers_save_the_network_game_with_the_models_notes() {
    i_slint_backend_testing::init_no_event_loop();
    let base = std::env::var_os("TEST_SCRATCH").map_or_else(|| std::path::PathBuf::from(env!("CARGO_TARGET_TMPDIR")), Into::into);
    let home = base.join(format!("go_net_annot_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&home);
    unsafe {
        iq_common::test_support::isolate_home(&home);
        std::env::set_var("XDG_CONFIG_HOME", home.join("config"));
        std::env::set_var("XDG_DATA_HOME", home.join("data"));
        std::env::set_var("SGW_PLAYER_DIR", home.join("player"));
        std::env::set_var("SGW_OFF", "1");
        for k in ["GO_SGF_DIR", "GO_ANNOTATED_IDEAS"] {
            std::env::remove_var(k);
        }
    }
    let go_dir = home.join("player").join("Go");
    let host = side();
    let guest = side();
    let sides = [&host, &guest];
    host.1.borrow_mut().cfg.set("net/size", json!("19"));
    let port = host.1.borrow_mut().net_host("Ann", 0, "B", "", "127.0.0.1").unwrap();
    guest.1.borrow_mut().net_join("Bo", "127.0.0.1", port, "").unwrap();
    assert!(pump(&sides, 10.0, || host.1.borrow().net_in_game() && guest.1.borrow().net_in_game()), "both are in the game");
    guest.1.borrow_mut().aids.top = true;

    for s in &sides {
        analyse(&mut s.1.borrow_mut(), 0, 0.0, &["Q16", "D16", "Q4"]);
    }
    for (k, (mv, c, lead)) in [("K10", Colour::B, -3.0), ("D4", Colour::W, -3.2), ("Q16", Colour::B, -2.9)].into_iter().enumerate() {
        let (me, other) = if c == Colour::B { (&host, &guest) } else { (&guest, &host) };
        let p = Move::from_gtp(mv, c).unwrap();
        let (x, y) = p.coords.unwrap();
        assert!(me.1.borrow_mut().play_at(x, y));
        assert!(pump(&sides, 10.0, || depth(&other.1.borrow()) == k + 1), "move {k} reached the other side");
        for s in &sides {
            let mut a = s.1.borrow_mut();
            let id = a.game.current;
            analyse(&mut a, id, lead, if k == 0 { &["Q16", "D16"] } else { &["C16", "Q4"] });
        }
    }
    pump(&sides, 0.3, || false);
    assert!(listing(&go_dir).is_empty(), "nothing saved during the game");

    guest.1.borrow_mut().resign_now();
    assert!(pump(&sides, 10.0, || listing(&go_dir).len() == 4), "both computers saved: {:?}", listing(&go_dir));
    assert!(pump(&sides, 20.0, || !host.1.borrow().annotated_running() && !guest.1.borrow().annotated_running()), "the explanations are done");
    for s in &sides {
        let st = s.1.borrow().status.clone();
        assert!(st.contains("Saved with 1 of 1 key moments explained") && st.contains(&go_dir.display().to_string()), "{st}");
    }
    let files = listing(&go_dir);
    let (hs, gs) = (one(&files, "_black_annotated", ".sgf"), one(&files, "_white_annotated", ".sgf"));
    let (hp, gp) = (one(&files, "_black_annotated", ".pdf"), one(&files, "_white_annotated", ".pdf"));
    let host_sgf = std::fs::read_to_string(go_dir.join(&hs)).unwrap();
    let guest_sgf = std::fs::read_to_string(go_dir.join(&gs)).unwrap();
    for (sgf, what) in [(&host_sgf, "host"), (&guest_sgf, "guest")] {
        assert!(sgf.contains("RE[B+R]") && sgf.contains("PB[Ann]") && sgf.contains("PW[Bo]"), "{what}: {sgf}");
        assert!(sgf.contains("Why: Black takes the corner at Q16"), "{what}: the model's note in the SGF");
    }
    assert!(host_sgf.contains("Network game: Black Ann (this computer, the host), White Bo (the guest's computer). Aids used: Black none; White hints."), "{host_sgf}");
    assert!(guest_sgf.contains("Network game: Black Ann (the host's computer), White Bo (this computer). Aids used: Black none; White hints."), "{guest_sgf}");
    for (p, who) in [(&hp, "Black Ann (this computer, the host)"), (&gp, "White Bo (this computer)")] {
        let t = pdf_text(&go_dir.join(p));
        assert!(t.contains("Why: Black takes the corner at Q16") && t.contains(who), "the PDF has the notes and the table: {t}");
    }
    pump(&sides, 0.5, || false);
    assert_eq!(listing(&go_dir).len(), 4);

    host.1.borrow_mut().net_new_game_requested();
    assert!(pump(&sides, 10.0, || guest.1.borrow().net_in_game() && depth(&guest.1.borrow()) == 0 && guest.1.borrow().end_result().is_none()), "the next game");
    let b = if host.1.borrow().net.as_ref().unwrap().colour == Some(Colour::B) { &host } else { &guest };
    let w = if std::ptr::eq(b, &host) { &guest } else { &host };
    assert!(b.1.borrow_mut().play_at(3, 3));
    assert!(pump(&sides, 10.0, || depth(&w.1.borrow()) == 1));
    assert!(w.1.borrow_mut().play_at(15, 15));
    assert!(pump(&sides, 10.0, || depth(&b.1.borrow()) == 2));
    assert_eq!(listing(&go_dir).len(), 4, "no save while the game goes on");
    guest.1.borrow_mut().net_leave();
    assert!(pump(&sides, 10.0, || host.1.borrow().left_prompt_up()), "the host's offer");
    assert!(host.1.borrow().status.contains("Bo has left the game"), "{}", host.1.borrow().status);
    host.1.borrow_mut().left_choose(1);
    assert!(pump(&sides, 10.0, || listing(&go_dir).len() == 8), "both saved the game cut short: {:?}", listing(&go_dir));
    let new: Vec<String> = listing(&go_dir).into_iter().filter(|f| f.ends_with(".sgf") && !files.contains(f)).collect();
    let texts: Vec<String> = new.iter().map(|f| std::fs::read_to_string(go_dir.join(f)).unwrap()).collect();
    assert!(texts.iter().any(|t| t.contains("The game was not finished: the player on this computer left the table.")), "the guest's file: {texts:?}");
    assert!(texts.iter().any(|t| t.contains("The game was not finished: Bo left at move 3.") && t.contains("(this computer, the host)")), "the host's file: {texts:?}");
    host.1.borrow_mut().shutdown();
    guest.1.borrow_mut().shutdown();
}
