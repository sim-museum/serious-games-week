// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use crate::MainWindow;

pub const STEPS: [f32; 9] = [0.7, 0.8, 0.9, 1.0, 1.15, 1.3, 1.5, 1.75, 2.0];
pub const COMPARE: &str = "bridge_compare";
pub const REVIEW: &str = "bridge_review";
pub const VIEWS: [(&str, &str); 14] = [
    ("compare", COMPARE),
    ("review", REVIEW),
    ("end", "bridge_end"),
    ("scores", "bridge_scores"),
    ("analysis", "bridge_analysis"),
    ("text", "bridge_text"),
    ("whatif", "bridge_whatif"),
    ("evalact", "bridge_evalact"),
    ("lessons", "bridge_lessons"),
    ("flow", "bridge_flow"),
    ("infer", "bridge_infer"),
    ("prefs", "bridge_prefs"),
    ("match", "bridge_match"),
    ("deal", "bridge_deal"),
];

fn get(w: &MainWindow, view: &str) -> Option<f32> {
    Some(match view {
        "compare" => w.get_cmp_text(),
        "review" => w.get_rv_text(),
        "end" => w.get_end_text(),
        "scores" => w.get_sc_text(),
        "analysis" => w.get_an_text(),
        "text" => w.get_ov_text(),
        "whatif" => w.get_wi_text(),
        "evalact" => w.get_ea_text(),
        "lessons" => w.get_ls_text(),
        "flow" => w.get_flow_text(),
        "infer" => w.get_inf_text(),
        "prefs" => w.get_pf_text(),
        "match" => w.get_mc_text(),
        "deal" => w.get_dent_text(),
        _ => return None,
    })
}

fn set(w: &MainWindow, view: &str, f: f32) {
    match view {
        "compare" => w.set_cmp_text(f),
        "review" => w.set_rv_text(f),
        "end" => w.set_end_text(f),
        "scores" => w.set_sc_text(f),
        "analysis" => w.set_an_text(f),
        "text" => w.set_ov_text(f),
        "whatif" => w.set_wi_text(f),
        "evalact" => w.set_ea_text(f),
        "lessons" => w.set_ls_text(f),
        "flow" => w.set_flow_text(f),
        "infer" => w.set_inf_text(f),
        "prefs" => w.set_pf_text(f),
        "match" => w.set_mc_text(f),
        "deal" => w.set_dent_text(f),
        _ => {}
    }
}

pub fn view_step(w: &MainWindow, view: &str, d: i32) -> bool {
    let Some(cur) = get(w, view) else { return false };
    let f = if d == 0 { 1.0 } else { step(cur, d) };
    if (f - cur).abs() < 1e-4 {
        return false;
    }
    set(w, view, f);
    if let Some((_, file)) = VIEWS.iter().find(|(n, _)| *n == view) {
        iq_ui::textzoom::save_view(file, f);
    }
    true
}

pub fn top_view(w: &MainWindow) -> Option<&'static str> {
    if w.get_lp_open() || w.get_palette_open() || w.get_fb_open() || w.get_bl_open() || w.get_me_open() || w.get_rp_open() || w.get_fm_open() {
        None
    } else if w.get_lessons_open() {
        Some("lessons")
    } else if w.get_ea_open() {
        Some("evalact")
    } else if w.get_de_open() {
        Some("deal")
    } else if w.get_pf_open() {
        Some("prefs")
    } else if w.get_mc_open() {
        Some("match")
    } else if w.get_overlay_open() {
        Some("text")
    } else if w.get_eval_open() || w.get_about_open() || w.get_room_open() || w.get_lobby_open() {
        None
    } else if w.get_wi_open() {
        Some("whatif")
    } else if w.get_flow_open() {
        Some("flow")
    } else if w.get_cmp_open() {
        Some("compare")
    } else if w.get_scores_open() {
        Some("scores")
    } else if w.get_review_open() {
        Some("review")
    } else if w.get_score_open() {
        Some("end")
    } else if w.get_an_open() {
        Some("analysis")
    } else if w.get_inf_w().open || w.get_inf_e().open {
        Some("infer")
    } else {
        None
    }
}

pub fn load(view: &str) -> f32 {
    iq_ui::textzoom::load_view(view, STEPS[0], STEPS[STEPS.len() - 1]).unwrap_or(1.0)
}

pub fn step(cur: f32, d: i32) -> f32 {
    let i = STEPS.iter().enumerate().min_by(|a, b| (a.1 - cur).abs().total_cmp(&(b.1 - cur).abs())).map(|(i, _)| i).unwrap_or(3) as i32;
    STEPS[(i + d.signum()).clamp(0, STEPS.len() as i32 - 1) as usize]
}

pub fn load_into(w: &MainWindow) {
    for (view, file) in VIEWS {
        set(w, view, load(file));
    }
}

pub fn compare_step(w: &MainWindow, d: i32) -> bool {
    let (cur, f) = (w.get_cmp_text(), step(w.get_cmp_text(), d));
    if (f - cur).abs() < 1e-4 {
        return false;
    }
    w.set_cmp_text(f);
    iq_ui::textzoom::save_view(COMPARE, f);
    true
}

pub fn review_step(w: &MainWindow, d: i32) -> bool {
    let (cur, f) = (w.get_rv_text(), step(w.get_rv_text(), d));
    if (f - cur).abs() < 1e-4 {
        return false;
    }
    w.set_rv_text(f);
    iq_ui::textzoom::save_view(REVIEW, f);
    true
}

pub fn key_step(text: &str) -> Option<i32> {
    match text {
        "+" | "=" => Some(1),
        "-" | "_" | "\u{2212}" => Some(-1),
        _ => None,
    }
}
