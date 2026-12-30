// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use crate::analysis;
use crate::kansas::{Moment, describe};
use crate::personalities::py_round;
use crate::rating::Profile;
use crate::rules::Color;
use serde_json::Value;

pub const CLIP: i32 = 1000;
pub const KANSAS_NODES: u32 = 30000;

pub fn chart_pt(width: i32, height: i32, n_evals: usize, i: usize, v: i32) -> (f64, f64) {
    let (w, h, n) = ((width - 20) as i64, (height - 20) as i64, (n_evals as i64 - 1).max(1));
    let v = v.clamp(-CLIP, CLIP);
    (10.0 + (w * i as i64) as f64 / n as f64, 10.0 + h as f64 * (0.5 - v as f64 / (2 * CLIP) as f64))
}

pub fn chart_hover_index(x: f64, width: i32, n_evals: usize) -> usize {
    let n = (n_evals as i64 - 1).max(1);
    let i = py_round((x - 10.0) / ((width - 20).max(1) as f64) * n as f64);
    i.clamp(0, n_evals as i64 - 1) as usize
}

pub fn describe_eval(evals: &[i32], sans: &[String], i: usize) -> String {
    let v = evals[i];
    let val = format!(
        "{}{}",
        if v.abs() >= analysis::MATE / 2 { "mate".to_string() } else { format!("{:+.2}", v as f64 / 100.0) },
        if v > 0 { " (White)" } else if v < 0 { " (Black)" } else { "" }
    );
    if i == 0 {
        return format!("Start: {val}");
    }
    format!("After {}{} {}: {val}", (i + 1) / 2, if i % 2 == 1 { "." } else { "..." }, sans[i - 1])
}

pub fn analysing_text(i: usize, n: usize) -> String {
    format!("Analysing the game\u{2026} move {} of {}", (i + 1) / 2, (n + 1) / 2)
}

pub fn kansas_progress_text(i: usize, n: usize) -> String {
    format!("<b>Self-capture moments</b> \u{2014} looking for the moments where Kramnik rules mattered\u{2026} move {} of {}", (i + 1) / 2, (n + 1) / 2)
}

fn s(n: usize) -> &'static str {
    if n == 1 { "" } else { "s" }
}

pub fn kansas_head(ms: &[Moment]) -> String {
    if ms.is_empty() {
        return "<b>Self-capture moments</b> \u{2014} nothing in this game depended on self-capture: it could have been ordinary chess. Kramnik chess often looks like that, until it doesn't.".to_string();
    }
    let count = |k: &str| ms.iter().filter(|m| m.kind == k).count();
    let (p, mi, t, sp) = (count("played"), count("missed"), count("trap"), count("spotted"));
    format!(
        "<b>Self-capture moments</b> \u{2014} {p} self-capture{} played, {mi} missed, {t} ordinary-chess move{} that lost here, {sp} found. Click one to see the position.",
        s(p),
        s(t)
    )
}

#[derive(Clone, Debug, PartialEq)]
pub struct MomentRow {
    pub text: String,
    pub ply: usize,
}

pub fn moment_rows(ms: &[Moment], human: Option<Color>, white: &str, black: &str) -> Vec<MomentRow> {
    ms.iter()
        .map(|m| {
            let who = if Some(m.side) == human { "You" } else if m.side == Color::W { white } else { black };
            MomentRow { text: format!("{who} \u{2014} {}", describe(m)), ply: m.ply }
        })
        .collect()
}

pub fn practice_for(ms: &[Moment], human: Option<Color>, mode: crate::game::Mode) -> Vec<crate::lessons::Exercise> {
    crate::academy::practice_exercises(ms, if matches!(mode, crate::game::Mode::Ai | crate::game::Mode::Net) { human } else { None })
}

pub fn practice_button(n: usize) -> Option<String> {
    if n == 0 { None } else { Some(format!("Practise {n} position{} from this game", s(n))) }
}

pub fn my_score(result: f64, human: Color) -> f64 {
    if human == Color::W { result } else { 1.0 - result }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Shown {
    pub kind: &'static str,
    pub head: String,
    pub suggested: Option<usize>,
    pub suggest_button: Option<String>,
}

#[allow(clippy::too_many_arguments)]
pub fn show(evals: &[i32], result: f64, sans: &[String], white: &str, black: &str, people: &[(String, i64)], current: &str, my_rating: i64, human: Color, rating_line: &str) -> Shown {
    let (kind, mut text) = analysis::summary(evals, result, sans, white, black);
    let score = my_score(result, human);
    let suggested = analysis::suggest_opponent(people, current, my_rating, score);
    if let Some((name, rating)) = people.iter().find(|(n, _)| n == current) {
        text.push(' ');
        text.push_str(&analysis::comment(kind, score, my_rating, *rating, name, sans));
    }
    let mut lines = vec![text];
    if !rating_line.is_empty() {
        lines.push(rating_line.to_string());
    }
    let mut suggest_button = None;
    if let Some(i) = suggested {
        let (name, rating) = &people[i];
        lines.push(format!("Suggested opponent: {name} ({rating})."));
        suggest_button = Some(format!("Play {name}"));
    }
    Shown { kind, head: lines.join("<br>"), suggested, suggest_button }
}

pub fn rating_points(p: &Profile) -> Vec<i64> {
    let start = p.history.first().and_then(|e| e["before"].as_i64()).unwrap_or(p.rating);
    std::iter::once(start).chain(p.history.iter().map(|e| e["after"].as_i64().unwrap_or(0))).collect()
}

pub fn rating_chart_pt(points: &[i64], width: i32, height: i32, i: usize, v: i64) -> (f64, f64) {
    let (lo, hi) = (points.iter().min().unwrap() - 50, points.iter().max().unwrap() + 50);
    let (w, h, n) = ((width - 60) as i64, (height - 30) as i64, (points.len() as i64 - 1).max(1));
    (50.0 + (w * i as i64) as f64 / n as f64, 15.0 + h as f64 * (1.0 - (v - lo) as f64 / (hi - lo).max(1) as f64))
}

pub fn rating_point_hollow(i: usize, provisional_games: usize) -> bool {
    0 < i && i <= provisional_games
}

pub fn rating_header(p: &Profile) -> String {
    format!(
        "<b>{}</b>: {} after {} rated game{}{}",
        p.name,
        p.rating,
        p.games,
        if p.games == 1 { "" } else { "s" },
        if p.provisional() { " (provisional)" } else { "" }
    )
}

pub fn ymd(t: i64) -> String {
    let [y, m, d, ..] = iq_common::localtime::local_parts(t);
    format!("{y:04}-{m:02}-{d:02}")
}

pub fn rating_rows(history: &[Value]) -> Vec<[String; 5]> {
    history
        .iter()
        .rev()
        .map(|e| {
            let result = e["result"].as_f64().unwrap_or(f64::NAN);
            let res = if result == 1.0 { "won".to_string() } else if result == 0.5 { "drew".to_string() } else if result == 0.0 { "lost".to_string() } else { e["result"].to_string() };
            let (before, after) = (e["before"].as_i64().unwrap_or(0), e["after"].as_i64().unwrap_or(0));
            [
                ymd(e["time"].as_i64().or_else(|| e["time"].as_f64().map(|f| f as i64)).unwrap_or(0)),
                format!("{} ({})", e["opponent"].as_str().unwrap_or(""), e["opponent_rating"].as_i64().unwrap_or(0)),
                match e.get("colour").and_then(Value::as_str) {
                    Some("w") => "White".to_string(),
                    Some("b") => "Black".to_string(),
                    _ => String::new(),
                },
                res,
                format!("{before} \u{2192} {after} ({:+})", after - before),
            ]
        })
        .collect()
}
