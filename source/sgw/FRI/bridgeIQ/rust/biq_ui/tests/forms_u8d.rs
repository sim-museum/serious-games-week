// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use biq_core::game::Phase;
use biq_ui::dealfilter::Filter;
use biq_ui::forms::{self, Act, Form};
use biq_ui::{headless, paths, Ctl, MainWindow};
use slint::{ComponentHandle, Model};
use std::path::PathBuf;

fn check(ok: bool, what: &str, fails: &mut Vec<String>) {
    println!("{} {}", if ok { "ok  " } else { "FAIL" }, what);
    if !ok {
        fails.push(what.to_string());
    }
}

fn find(ctl: &Ctl, act: Act) -> i32 {
    let s = ctl.shared.lock().unwrap();
    let f = s.fm.active.as_ref().expect("a form is open");
    forms::layout(f, &s).rows.iter().position(|r| r.1 == act).unwrap_or_else(|| panic!("no row for {act:?}")) as i32
}

fn labels(win: &MainWindow) -> Vec<String> {
    win.get_fm_rows().iter().map(|r| r.label.to_string()).collect()
}

fn main() {
    biq_ui::testenv::isolate();
    let size = (1400u32, 900u32);
    let real_home = biq_ui::testenv::real_home();
    let out = std::env::var("BIQ_TEST_SHOTS").map(PathBuf::from).unwrap_or_else(|_| real_home.join("sgw/out/u8d_shots"));
    std::fs::create_dir_all(&out).unwrap();
    let pack_tools = std::env::var("BIQ_U8D_TOOLS").map(PathBuf::from).unwrap_or_else(|_| real_home.join("sgw/FRI/biq_harness/tools"));
    let scratch = std::env::temp_dir().join(format!("biq_forms_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&scratch);
    let home = scratch.join("home");
    std::fs::create_dir_all(&home).unwrap();
    unsafe {
        std::env::set_var("HOME", &home);
        std::env::set_var("XDG_CONFIG_HOME", home.join(".config"));
        std::env::set_var("XDG_CACHE_HOME", home.join(".cache"));
        std::env::set_var("XDG_DATA_HOME", home.join(".local/share"));
        std::env::set_var("XDG_CONFIG_HOME", home.join(".config"));
        std::env::set_var("BIQ_LOG_DIR", home.join("biq_log"));
        std::env::set_var("BIQ_NO_CLOSED_ROOM", "1");
        std::env::set_var("BIQ_BLUNDER_CHECK", "0");
        std::env::set_var("IQ_LLM_KEEP_WARM", "0");
        std::env::set_var("IQ_LLM_BASE_URL", biq_ui::fake_llm::DEAD_URL);
        std::env::set_var("BIQ_TOOLS_DIR", scratch.join("no_tools"));
        for v in ["SGW_HOME", "SGW_PLAYER_DIR", "BIQ_COPY_DIR"] {
            std::env::remove_var(v);
        }
    }
    let toml = home.join(".config/sgw/bridge.toml");
    let mut fails: Vec<String> = vec![];
    let adapter = headless::install(size.0, size.1);
    let shot = |name: &str| {
        let p = out.join(name);
        match headless::render_png(&adapter, size.0, size.1, &p) {
            Ok(()) => println!("saved {}", p.display()),
            Err(e) => println!("shot {name} failed: {e}"),
        }
    };
    let win = MainWindow::new().expect("window");
    win.show().expect("show");
    let ctl = Ctl::new(&win, paths::find_env(), 1);

    check(ctl.shared.lock().unwrap().closed_on(), "the closed room is on by default", &mut fails);
    ctl.run_command(forms::C_SINGLE);
    check(!ctl.shared.lock().unwrap().closed_on(), "Deal > Single deal: no closed room for new boards", &mut fails);
    ctl.run_command(forms::C_SINGLE);
    check(ctl.shared.lock().unwrap().closed_on(), "and back", &mut fails);

    ctl.run_form(forms::C_DEAL_FILTER);
    check(win.get_fm_open() && win.get_fm_title().as_str() == "Deal Filter", "Deal Filter opens", &mut fails);
    let n_rows = win.get_fm_rows().row_count();
    check(n_rows == 21, &format!("{n_rows} rows (switch, six HCP rows, two shape blocks, six features)"), &mut fails);
    shot("rust_form_deal_filter.png");
    win.invoke_fm_toggled(find(&ctl, Act::DfEnable));
    win.invoke_fm_edited(find(&ctl, Act::DfHcp(2)) * 10, "30".into());
    win.invoke_fm_edited(find(&ctl, Act::DfHcp(2)) * 10 + 1, "10".into());
    win.invoke_fm_btn(2);
    check(win.get_fm_open() && win.get_fm_note().contains("HCP South: minimum (30) > maximum (10)"), &format!("min above max is refused: {}", win.get_fm_note()), &mut fails);
    shot("rust_form_deal_filter_error.png");
    win.invoke_fm_edited(find(&ctl, Act::DfHcp(2)) * 10, "14".into());
    win.invoke_fm_edited(find(&ctl, Act::DfHcp(2)) * 10 + 1, "19".into());
    win.invoke_fm_toggled(find(&ctl, Act::DfFeature(0)));
    win.invoke_fm_toggled(find(&ctl, Act::DfFeature(5)));
    win.invoke_fm_btn(2);
    check(!win.get_fm_open(), "OK closes the page", &mut fails);
    let flt: Filter = ctl.shared.lock().unwrap().fm.filter.clone().expect("the filter is on");
    check(flt.hcp[2] == (14, 19) && flt.features[0] && flt.features[5] && !flt.features[1], "the filter holds what was typed", &mut fails);
    let saved = std::fs::read_to_string(&toml).unwrap_or_default();
    println!("{saved}");
    check(saved.contains("[deal_filter]") && saved.contains("14-19"), "the filter is kept in bridge.toml", &mut fails);
    let mut ok_deals = 0;
    for _ in 0..8 {
        ctl.new_deal();
        let s = ctl.shared.lock().unwrap();
        let g = s.game.as_ref().expect("a deal");
        let h = &g.original;
        let hands = [biq_core::models::Hand { cards: h[0].clone() }, biq_core::models::Hand { cards: h[1].clone() }, biq_core::models::Hand { cards: h[2].clone() }, biq_core::models::Hand { cards: h[3].clone() }];
        if flt.passes(&hands) {
            ok_deals += 1;
        }
    }
    check(ok_deals == 8, &format!("{ok_deals} of 8 new deals match the filter"), &mut fails);
    drop(ctl);
    let ctl = Ctl::new(&win, paths::find_env(), 1);
    check(ctl.shared.lock().unwrap().fm.filter.as_ref() == Some(&flt), "a restart keeps the filter", &mut fails);
    ctl.run_form(forms::C_DEAL_FILTER);
    win.invoke_fm_btn(1);
    win.invoke_fm_btn(2);
    check(ctl.shared.lock().unwrap().fm.filter.is_none() && !std::fs::read_to_string(&toml).unwrap_or_default().contains("deal_filter"), "Clear All + OK removes the filter", &mut fails);

    ctl.new_deal();
    ctl.run_form(forms::C_PLAYERS);
    check(win.get_fm_title().as_str() == "Players" && labels(&win).iter().any(|l| l.starts_with("All Computer")), "Players opens", &mut fails);
    shot("rust_form_players.png");
    win.invoke_fm_toggled(find(&ctl, Act::PlMode(2)));
    win.invoke_fm_btn(2);
    check(ctl.shared.lock().unwrap().autoplay, "All Computer turns Autoplay on", &mut fails);
    ctl.run_form(forms::C_PLAYERS);
    win.invoke_fm_toggled(find(&ctl, Act::PlMode(0)));
    win.invoke_fm_picked(find(&ctl, Act::PlKind(0)), 0);
    win.invoke_fm_picked(find(&ctl, Act::PlKind(2)), 1);
    win.invoke_fm_btn(2);
    ctl.new_deal();
    {
        let s = ctl.shared.lock().unwrap();
        check(s.human == 0 && s.game.as_ref().map(|g| g.human) == Some(0), "a Human North is the person's seat from the next deal", &mut fails);
    }

    ctl.run_form(forms::C_PRINT);
    check(win.get_fm_open() && win.get_fm_title().as_str() == "Print current hand", "Print opens", &mut fails);
    shot("rust_form_print.png");
    win.invoke_fm_btn(1);
    let note1 = win.get_fm_note().to_string();
    win.invoke_fm_btn(2);
    let note2 = win.get_fm_note().to_string();
    let dir = home.join("sgw/Bridge");
    let html = std::fs::read_to_string(dir.join("print-001.html")).unwrap_or_default();
    let pdf = std::fs::read(dir.join("print-002.pdf")).unwrap_or_default();
    check(note1.starts_with("Saved") && html.starts_with("<html>") && html.contains("Board ") && html.ends_with("</body></html>"), &format!("HTML saved: {note1}"), &mut fails);
    check(note2.starts_with("Saved") && pdf.starts_with(b"%PDF-1.4") && pdf.ends_with(b"%%EOF\n"), &format!("PDF saved: {note2}"), &mut fails);
    if let Ok(o) = std::process::Command::new("pdftotext").arg("-layout").arg(dir.join("print-002.pdf")).arg("-").output() {
        let t = String::from_utf8_lossy(&o.stdout).to_string();
        check(o.status.success() && t.contains("Board") && t.contains("Dealer:"), &format!("pdftotext reads the PDF: {:?}", t.lines().take(3).collect::<Vec<_>>()), &mut fails);
        println!("{t}");
    }
    win.invoke_fm_btn(0);

    ctl.run_form(forms::C_COMPETE);
    check(labels(&win).iter().any(|l| l.starts_with("No problems found")), "Compete or pass without the pack says so", &mut fails);
    shot("rust_form_compete_nopack.png");
    win.invoke_fm_btn(2);
    ctl.run_form(forms::C_DEFENCE);
    check(labels(&win).iter().any(|l| l.starts_with("No defence problems found")), "Defence trainer without the pack says so", &mut fails);
    win.invoke_fm_btn(2);
    if pack_tools.join("runs/mine/compete_pack.jsonl").exists() {
        unsafe { std::env::set_var("BIQ_TOOLS_DIR", &pack_tools) };
        ctl.run_form(forms::C_COMPETE);
        check(labels(&win).iter().any(|l| l.starts_with("Bid ")) && labels(&win).iter().any(|l| l == "Pass"), "Compete or pass shows a problem with Bid / Pass", &mut fails);
        shot("rust_form_compete.png");
        win.invoke_fm_toggled(find(&ctl, Act::QzAnswer(0)));
        let l = labels(&win);
        check(l.iter().any(|x| x.starts_with("Right.") || x.starts_with("Wrong.")) && l.iter().any(|x| x == "Next problem") && l.iter().any(|x| x.contains("answered")), "answering gives the verdict, Next problem and the score", &mut fails);
        shot("rust_form_compete_answer.png");
        win.invoke_fm_toggled(find(&ctl, Act::QzNext));
        win.invoke_fm_btn(2);
        ctl.run_form(forms::C_DEFENCE);
        check(labels(&win).iter().any(|l| l.starts_with("Contract:")), "Defence trainer shows a problem", &mut fails);
        shot("rust_form_defence.png");
        win.invoke_fm_toggled(1000 + find(&ctl, Act::DtRow) * 100);
        let l = labels(&win);
        check(l.iter().any(|x| x == "Best defence." || x.starts_with("That gives away")) && l.iter().any(|x| x.starts_with("The solver's line")), "answering gives the double-dummy verdict and the solver's line", &mut fails);
        shot("rust_form_defence_answer.png");
        win.invoke_fm_btn(2);
    } else {
        println!("(no developer pack at {}: the quiz parts with a pack are not run)", pack_tools.display());
    }
    check(ctl.shared.lock().unwrap().game.as_ref().map(|g| g.phase != Phase::Done).unwrap_or(true), "the board was never disturbed by the dialogs", &mut fails);
    let n = fails.len();
    println!("{}", if n == 0 { "forms_u8d: all ok".to_string() } else { format!("forms_u8d: {n} FAIL") });
    let _ = std::fs::remove_dir_all(&scratch);
    biq_core::game::exit_clean(if n == 0 { 0 } else { 1 });
}
