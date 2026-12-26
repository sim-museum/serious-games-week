// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
#[path = "../../kramnik/tests/pgn_fixture/mod.rs"]
mod pgn_fixture;

use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::Arc;
use std::time::{Duration, Instant};

use iq_llm::Request;
use kramnik::pgn_ideas::Describer;
use kramnik::Color;
use kramnik_ui::dialogs::PostGame;
use kramnik_ui::App;
use serde_json::{json, Value};

struct Stub {
    calls: AtomicUsize,
    hold: usize,
    open: Arc<AtomicBool>,
}

impl Describer for Stub {
    fn ask(&self, _req: &Request) -> Result<Value, String> {
        let n = self.calls.fetch_add(1, Ordering::SeqCst) + 1;
        if n == self.hold {
            while !self.open.load(Ordering::SeqCst) {
                std::thread::sleep(Duration::from_millis(5));
            }
        }
        Ok(json!({"idea": "The line brings a piece to an active square and keeps the king safe."}))
    }
    fn model_id(&self) -> String {
        "stub".into()
    }
    fn writer(&self) -> String {
        "stub model".into()
    }
}

static LOCK: std::sync::Mutex<()> = std::sync::Mutex::new(());

fn setup(tag: &str) -> (App, std::path::PathBuf) {
    static HOME: std::sync::Once = std::sync::Once::new();
    HOME.call_once(|| unsafe {
        iq_common::test_support::scratch_home(module_path!());
    });
    let dir = std::env::temp_dir().join(format!("kramnik_ui_pgn_ideas_{tag}_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let mut a = App::new();
    a.dlg.llm = Some(iq_llm::Config::default().with_backend(iq_llm::Backend::None));
    a.dlg.post = Some(PostGame {
        id: 1,
        moves: vec![],
        sans: vec![],
        result: 0.5,
        white: "You".into(),
        black: "Opponent".into(),
        human: Color::W,
        mode: kramnik::Mode::Ai,
        current: "Opponent".into(),
        my_rating: 1500,
        rating_line: String::new(),
        people: vec![],
        head: String::new(),
        evals: None,
        shown: None,
        hover: None,
        kansas: String::new(),
        moments: None,
        rows: vec![],
        sel: None,
        practice_text: String::new(),
        facts: Some(pgn_fixture::po_game()),
        tab_summary: true,
        save_status: String::new(),
        coach: Default::default(),
        cancel: Arc::new(AtomicBool::new(false)),
        ideas: Default::default(),
        ideas_run: None,
        saved_dir: String::new(),
        opened: None,
    });
    (a, dir)
}

fn annotated(dir: &std::path::Path) -> String {
    let f = std::fs::read_dir(dir).unwrap().flatten().map(|e| e.path()).find(|p| p.to_string_lossy().ends_with("_annotated.pgn")).expect("the annotated PGN");
    std::fs::read_to_string(f).unwrap().split_whitespace().collect::<Vec<_>>().join(" ")
}

fn pump_until(a: &mut App, what: &str, cond: impl Fn(&App) -> bool) {
    let end = Instant::now() + Duration::from_secs(20);
    while !cond(a) {
        assert!(Instant::now() < end, "timed out waiting for {what}");
        a.pump();
        std::thread::sleep(Duration::from_millis(5));
    }
}

#[test]
fn save_then_explain_then_cancel_and_save_again() {
    let _g = LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let (mut a, dir) = setup("run");
    unsafe {
        std::env::set_var("KRAMNIK_PGN_DIR", &dir);
        std::env::set_var("KRAMNIK_NO_OPEN", "1");
    }

    a.post_save_summary();
    let p = a.dlg.post.as_ref().unwrap();
    assert!(p.ideas_run.is_none(), "{}", p.save_status);
    assert!(p.save_status.starts_with(&format!("Saved in {}: kramnik_", dir.display())), "{}", p.save_status);
    assert!(p.save_status.contains("_annotated.pgn and .pdf"), "{}", p.save_status);
    a.post_open_folder();
    assert_eq!(a.dlg.post.as_ref().unwrap().opened.as_deref(), Some(dir.to_string_lossy().as_ref()));
    let plain = annotated(&dir);
    assert!(!plain.contains("explanations of the engine's lines") && plain.contains("[%eval"));

    let open = Arc::new(AtomicBool::new(false));
    let stub = Arc::new(Stub { calls: AtomicUsize::new(0), hold: 3, open: open.clone() });
    a.dlg.pgn_describer = Some(stub.clone());
    std::fs::remove_dir_all(&dir).unwrap();
    std::fs::create_dir_all(&dir).unwrap();
    a.post_save_summary();
    assert!(a.dlg.post.as_ref().unwrap().ideas_run.is_some(), "the explanations are being written");
    assert!(!annotated(&dir).contains("explanations of the engine's lines"), "the files are saved before any answer");
    pump_until(&mut a, "two answers", |a| a.dlg.post.as_ref().unwrap().save_status.starts_with("Adding explanations to the PGN... 2 of 8."));
    a.post_save_summary();
    let p = a.dlg.post.as_ref().unwrap();
    assert!(p.ideas_run.is_none());
    assert!(p.save_status.starts_with("Explanations stopped: 2 of 8 engine lines explained. Saved in "), "{}", p.save_status);
    assert_eq!(p.ideas.len(), 2);
    let two = annotated(&dir);
    assert_eq!(two.matches("The line brings a piece to an active square").count(), 2, "{two}");
    assert!(two.contains("explanations of the engine's lines written by the stub model"));
    open.store(true, Ordering::SeqCst);

    std::fs::remove_dir_all(&dir).unwrap();
    std::fs::create_dir_all(&dir).unwrap();
    let before = stub.calls.load(Ordering::SeqCst);
    a.post_save_summary();
    assert_eq!(annotated(&dir).matches("The line brings a piece to an active square").count(), 2);
    pump_until(&mut a, "the end of the run", |a| a.dlg.post.as_ref().unwrap().ideas_run.is_none());
    let p = a.dlg.post.as_ref().unwrap();
    assert!(p.save_status.starts_with("8 of 8 engine lines explained. Saved in "), "{}", p.save_status);
    assert_eq!(annotated(&dir).matches("The line brings a piece to an active square").count(), 8);
    let pdf = std::fs::read_dir(&dir).unwrap().flatten().map(|e| e.path()).find(|p| p.to_string_lossy().ends_with("_annotated.pdf")).expect("the PDF");
    let sum = iq_report::check::check(&std::fs::read(&pdf).unwrap()).expect("a valid PDF");
    let text: String = (0..sum.pages).map(|i| sum.page_text(i)).collect::<Vec<_>>().join(" ").split_whitespace().collect::<Vec<_>>().join(" ");
    assert_eq!(text.matches("The line brings a piece to an active square").count(), 8, "{text}");
    assert_eq!(pdf.with_extension("pgn").file_name().unwrap().to_string_lossy(), std::path::Path::new(&std::fs::read_dir(&dir).unwrap().flatten().map(|e| e.path()).find(|p| p.to_string_lossy().ends_with("_annotated.pgn")).unwrap()).file_name().unwrap().to_string_lossy(), "the same base name");
    assert!(stub.calls.load(Ordering::SeqCst) - before <= 8);
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn the_finished_annotation_is_saved_by_itself() {
    let _g = LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let (mut a, dir) = setup("auto");
    let pgn_dir = dir.join("auto");
    std::fs::create_dir_all(&pgn_dir).unwrap();
    let f = a.dlg.post.as_mut().unwrap().facts.take().unwrap();
    a.dlg.postgame_auto = true;
    unsafe {
        std::env::set_var("KRAMNIK_PGN_DIR", &pgn_dir);
        std::env::set_var("KRAMNIK_NO_OPEN", "1");
    }
    a.on_post_summary(1, f);
    let names: Vec<String> = std::fs::read_dir(&pgn_dir).unwrap().flatten().map(|e| e.file_name().to_string_lossy().to_string()).collect();
    assert!(names.iter().any(|n| n.ends_with("_annotated.pgn")) && names.iter().any(|n| n.ends_with("_annotated.pdf")), "{names:?}");
    let _ = std::fs::remove_dir_all(&dir);
}
