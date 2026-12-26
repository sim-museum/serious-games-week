// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use go::annotated::Describer;
use go::sgf::{Colour, Move};
use iq_llm::Request;
use serde_json::{json, Value};
use slint::{ComponentHandle, Model};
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

fn analyse(a: &mut go_ui::App, id: usize, lead: f64, pv: &[&str]) {
    let wr = 1.0 / (1.0 + (-lead / 5.0).exp());
    let mut aj = json!({"rootInfo": {"scoreLead": lead, "winrate": wr, "visits": 100},
        "moveInfos": [{"move": pv[0], "pv": pv, "scoreLead": lead, "winrate": wr, "order": 0, "visits": 80}]});
    a.game.tree.set_analysis(id, &mut aj, None, false, false, false).unwrap();
}

fn listing(dir: &std::path::Path) -> Vec<String> {
    let mut v: Vec<String> = std::fs::read_dir(dir).map(|r| r.flatten().map(|e| e.file_name().to_string_lossy().into_owned()).collect()).unwrap_or_default();
    v.sort();
    v
}

#[test]
fn game_end_saves_sgf_and_pdf_once_and_the_menu_does_it_again() {
    i_slint_backend_testing::init_no_event_loop();
    let base = std::env::var_os("TEST_SCRATCH").map_or_else(|| std::path::PathBuf::from(env!("CARGO_TARGET_TMPDIR")), Into::into);
    let home = base.join(format!("go_annot_{}", std::process::id()));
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
    let (win, st) = go_ui::build();
    {
        let mut a = st.borrow_mut();
        a.engine_allowed = false;
        a.cfg.path = None;
    }
    go_ui::refresh(&win, &st);
    let m = win.get_menu();
    let items: Vec<(i32, String)> = (0..m.row_count()).filter_map(|i| m.row_data(i)).map(|e| (e.id, e.text.to_string())).collect();
    assert!(items.iter().any(|(id, t)| *id == go_ui::C_ANNOTATED as i32 && t == go_ui::annotated_ui::MENU_SAVE), "{items:?}");
    assert!(items.iter().any(|(id, t)| *id == go_ui::C_OPEN_FOLDER as i32 && t == "Open the folder of the saved games"));

    let mut a = st.borrow_mut();
    a.players[1].ai = true;
    assert!(!a.annot.auto, "a window built without run() saves nothing by itself");
    a.annot.auto = true;
    a.annot.describer = Some(Arc::new(Stub));
    analyse(&mut a, 0, 0.0, &["Q16", "D16", "Q4"]);
    for (k, (mv, c, lead)) in [("K10", Colour::B, -3.0), ("D4", Colour::W, -3.2), ("Q16", Colour::B, -2.9)].into_iter().enumerate() {
        let id = a.game.play(Move::from_gtp(mv, c).unwrap(), false).unwrap();
        analyse(&mut a, id, lead, if k == 0 { &["Q16", "D16"] } else { &["C16", "Q4"] });
    }
    let cur = a.game.current;
    assert!(a.end_result().is_none());
    assert!(!a.annotated_step(), "no save before the end");
    a.game.end_states.insert(cur, "B+R".into());
    assert!(a.annotated_step(), "the end of the game saves");
    let files = listing(&go_dir);
    assert_eq!(files.len(), 2, "{files:?}");
    assert!(files[0].starts_with("go_") && files[0].ends_with("_annotated.pdf") && files[0].len() == "go_20261212_101530_annotated.pdf".len(), "seconds in the name: {files:?}");
    assert!(files[1].ends_with("_annotated.sgf") && files[0].trim_end_matches(".pdf") == files[1].trim_end_matches(".sgf"));
    let status = a.status.clone();
    assert!(status.contains(&files[0]) && status.contains(&files[1]) && status.contains(&go_dir.display().to_string()), "{status}");
    let end = Instant::now() + Duration::from_secs(20);
    while a.annotated_running() {
        assert!(Instant::now() < end, "no explanation");
        a.annotated_step();
        std::thread::sleep(Duration::from_millis(20));
    }
    assert!(a.status.contains("Saved with 1 of 1 key moments explained") && a.status.contains(&go_dir.display().to_string()), "{}", a.status);
    let sgf = std::fs::read_to_string(go_dir.join(&files[1])).unwrap();
    assert!(sgf.contains("RE[B+R]") && sgf.contains("Why: Black takes the corner at Q16"), "{sgf}");
    assert!(sgf.contains("(;B[jj]") && sgf.contains("(;B[pd]C[The engine's line instead of move 1"), "{sgf}");
    let pdf = std::fs::read(go_dir.join(&files[0])).unwrap();
    let s = iq_report::check::check(&pdf).expect("valid pdf");
    let text: String = (0..s.pages).map(|p| s.page_text(p)).collect();
    assert!(text.contains("Why: Black takes the corner at Q16"), "the PDF was written again with the explanation");
    assert!(!a.annotated_step());
    assert_eq!(listing(&go_dir).len(), 2);
    a.save_annotated(false);
    while a.annotated_running() {
        a.annotated_step();
        std::thread::sleep(Duration::from_millis(20));
    }
    let files = listing(&go_dir);
    assert_eq!(files.len(), 4, "{files:?}");
    a.annot.opened = Some(None);
    a.open_saved_folder();
    assert_eq!(a.annot.opened, Some(Some(go_dir.clone())));
    drop(a);
    let _ = std::fs::remove_dir_all(&home);
}
