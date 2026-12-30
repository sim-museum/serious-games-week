// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use crate::analysis::{kmh, laptime, Session};
use crate::ld::Meta;
use iq_llm::{AnalysisRequest, Question, Transcript};
use serde_json::json;

pub struct Verdicts {
    pub worst_corner: Option<(usize, f64)>,
    pub theoretical_gain: f64,
    pub clean_laps: usize,
}

pub fn verdicts(s: &Session) -> Verdicts {
    let clean_laps = s.laps.iter().filter(|l| l.clean()).count();
    let Some(bi) = s.best else { return Verdicts { worst_corner: None, theoretical_gain: 0.0, clean_laps } };
    let mut worst: Option<(usize, f64)> = None; let mut gain = 0.0;
    for c in &s.corners {
        let Some(bt) = c.laps[bi].seg_time else { continue };
        let others: Vec<f64> = c.laps.iter().enumerate().filter(|(i, _)| *i != bi && s.laps[*i].clean())
            .filter_map(|(_, cl)| cl.seg_time.map(|t| t - bt)).collect();
        if !others.is_empty() {
            let m = others.iter().sum::<f64>() / others.len() as f64;
            if worst.map_or(true, |w| m > w.1) { worst = Some((c.num, m)); }
        }
        let best_seg = c.laps.iter().filter_map(|cl| cl.seg_time).fold(f64::INFINITY, f64::min);
        if best_seg.is_finite() { gain += bt - best_seg; }
    }
    Verdicts { worst_corner: worst, theoretical_gain: gain, clean_laps }
}

pub fn transcript(meta: &Meta, s: &Session, v: &Verdicts) -> Transcript {
    let best = s.best.map(|i| &s.laps[i]);
    let mut t = Transcript::new("julia racer (1960s Grand Prix car simulation)", "practice session, one driver")
        .player("driver", format!("car {}", meta.vehicle))
        .note(format!("Track: {}, lap length {:.0} m. Date {} {}.", meta.venue, s.lap_length, meta.date, meta.time))
        .note(format!("{} complete laps, {} of them clean (whole lap, no reset, no off-track, no stop).", s.laps.len(), v.clean_laps))
        .note("Corners are numbered in lap order: each is a place where the best lap slows down. Distances are metres from the start/finish line. Speeds in km/h. 'Lifts' = closes the throttle; brake is the pedal force in percent.");
    if let Some(b) = best {
        t = t.note(format!("Best lap: lap {} in {}.", b.num, laptime(b.time)));
        if v.theoretical_gain > 0.05 {
            t = t.note(format!("Theoretical best (each corner at its session best): {} ({:.2} s faster).", laptime(b.time - v.theoretical_gain), v.theoretical_gain));
        }
        if let Some((c, loss)) = v.worst_corner {
            t = t.note(format!("Computed: corner {c} loses the most time on the other clean laps, {loss:+.2} s per lap on average against the best lap."));
        }
    }
    for l in &s.laps {
        let mut facts: Vec<(String, String)> = vec![("lap time".into(), laptime(l.time)), ("top speed".into(), kmh(l.max_speed))];
        if let Some(b) = best { if l.comparable { facts.push(("against best lap".into(), format!("{:+.3} s", l.time - b.time))); } }
        if !l.reset_at.is_empty() { facts.push(("car reset (lap not comparable) at".into(), l.reset_at.iter().map(|d| format!("{d:.0} m")).collect::<Vec<_>>().join(", "))); }
        if !l.off_track_at.is_empty() { facts.push(("off track at".into(), l.off_track_at.iter().map(|d| format!("{d:.0} m")).collect::<Vec<_>>().join(", "))); }
        if !l.stopped_at.is_empty() { facts.push(("stopped (spin or crash) at".into(), l.stopped_at.iter().map(|d| format!("{d:.0} m")).collect::<Vec<_>>().join(", "))); }
        let f: Vec<(&str, &str)> = facts.iter().map(|(a, b)| (a.as_str(), b.as_str())).collect();
        t.event(format!("Lap {}", l.num), &f);
    }
    if let Some(bi) = s.best {
        for c in &s.corners {
            let b = &c.laps[bi];
            let lift = |cl: &crate::analysis::CornerLap| match cl.lift_at {
                Some(d) => format!("lifts at {d:.0} m{}", if cl.max_brake > 0.05 { format!(" and brakes up to {:.0}%", cl.max_brake * 100.0) } else { ", no brake".into() }),
                None => "keeps the throttle open".into() };
            let mut facts: Vec<(String, String)> = vec![
                ("best lap".into(), format!("{}, entry {}, slowest {} at {:.0} m in gear {}, exit {}",
                    lift(b), kmh(b.v_entry), kmh(b.v_min), b.min_at, b.gear, kmh(b.v_exit))),
            ];
            for (i, cl) in c.laps.iter().enumerate() {
                if i == bi { continue; }
                let mut parts = vec![];
                if !s.laps[i].comparable { facts.push((format!("lap {}", cl.lap), "not comparable (car reset or pit lane)".into())); continue; }
                match (cl.lift_at, b.lift_at) {
                    (Some(d), Some(bd)) => parts.push(format!("lifts {:.0} m {}", (d - bd).abs(), if d < bd { "earlier" } else { "later" })),
                    (None, Some(_)) => parts.push("keeps the throttle open".into()),
                    (Some(d), None) => parts.push(format!("lifts at {d:.0} m")),
                    _ => {}
                }
                if (cl.max_brake - b.max_brake).abs() > 0.1 { parts.push(format!("brake {:.0}%", cl.max_brake * 100.0)); }
                if cl.v_min.is_finite() && b.v_min.is_finite() { parts.push(format!("slowest {:+.0} km/h", (cl.v_min - b.v_min) * 3.6)); }
                if cl.v_exit.is_finite() && b.v_exit.is_finite() { parts.push(format!("exit {:+.0} km/h", (cl.v_exit - b.v_exit) * 3.6)); }
                if cl.gear != b.gear && cl.gear > 0 { parts.push(format!("gear {}", cl.gear)); }
                if let (Some(a), Some(bt)) = (cl.seg_time, b.seg_time) { parts.push(format!("time {:+.2} s", a - bt)); }
                let lap = &s.laps[i];
                if !lap.clean() { parts.push("(lap not clean)".into()); }
                facts.push((format!("lap {}", cl.lap), parts.join(", ")));
            }
            let f: Vec<(&str, &str)> = facts.iter().map(|(a, b)| (a.as_str(), b.as_str())).collect();
            t.event(format!("Corner {} (slowest point near {:.0} m; segment {:.0}-{:.0} m)", c.num, c.min_at, c.seg_start, c.seg_end), &f);
        }
    }
    t
}

pub const SYSTEM_ROLE: &str = "You are a calm, precise motor racing driving coach. You explain telemetry facts to the driver in plain words. You only use the numbers given; you never invent corners, laps or numbers.";

pub fn request(s: &Session, v: &Verdicts, t: Transcript) -> AnalysisRequest {
    let corner_nums: Vec<usize> = s.corners.iter().map(|c| c.num).collect();
    let corner_events: Vec<usize> = (s.laps.len() + 1..=s.laps.len() + s.corners.len()).collect();
    let lap_events: Vec<usize> = (1..=s.laps.len()).collect();
    let mut qs = vec![
        Question::new("summary", "In two or three sentences, tell the driver how the session went: best lap, consistency, and any off-track moments or stops, using the numbers in the transcript.",
                      json!({"type": "string"})).about(&lap_events),
    ];
    if !corner_nums.is_empty() && v.clean_laps >= 2 {
        qs.push(Question::new("focus_corner", "Which ONE corner should the driver work on first to gain the most time? Give its number, and as the reason say HOW the driving there differs from the best lap (where the driver lifts or brakes, the speeds, the gear), quoting those numbers; do not just repeat the time lost.",
                              json!({"type": "object", "properties": {"corner": {"type": "integer", "enum": corner_nums}, "reason": {"type": "string"}}, "required": ["corner", "reason"]}))
                  .about(&corner_events));
        qs.push(Question::new("advice", "For that corner, give the driver ONE concrete instruction (where to lift or brake, entry speed, gear, or when to open the throttle), based on how the best lap differs from the others there.",
                              json!({"type": "string"})).about(&corner_events));
    }
    if v.clean_laps >= 2 {
        qs.push(Question::new("consistency", "How consistent were the clean laps? Choose one rating and give one sentence why, quoting lap times.",
                              json!({"type": "object", "properties": {"rating": {"type": "string", "enum": ["very consistent", "consistent", "inconsistent"]}, "why": {"type": "string"}}, "required": ["rating", "why"]}))
                  .about(&lap_events));
    }
    AnalysisRequest::new(SYSTEM_ROLE, t, qs)
}

pub const BOOK_TOPIC: &str = "racing";
pub const CACHE_GAME: &str = "racer";
pub const PROMPT_VERSION: &str = "rc-books-1";
pub const REFERENCE_CAP_TOKENS: usize = 3600;

const SUMMARY_CULTURE: &str = " If an entry of the CULTURE section truly fits this session, you may add one short sentence that ties it to the facts, following its rules of use.";

pub fn clean_spread(s: &Session) -> Option<f64> {
    let clean: Vec<f64> = s.laps.iter().filter(|l| l.clean()).map(|l| l.time).collect();
    if clean.len() < 2 { return None; }
    let (lo, hi) = clean.iter().fold((f64::INFINITY, f64::NEG_INFINITY), |a, &t| (a.0.min(t), a.1.max(t)));
    Some(hi - lo)
}

pub fn consistency_band(spread: f64) -> &'static str {
    if spread <= 0.5 { "very consistent" } else if spread <= 1.5 { "consistent" } else { "inconsistent" }
}

pub fn rating_fits(rating: &str, spread: f64) -> bool {
    match rating {
        "very consistent" => spread <= 0.75,
        "consistent" => spread <= 1.75,
        "inconsistent" => spread >= 1.25,
        _ => false,
    }
}

pub fn check(answer: &serde_json::Value, s: &Session, v: &Verdicts) -> Vec<String> {
    let mut notes = vec![];
    if let (Some(fc), Some((c, _))) = (answer.get("focus_corner"), v.worst_corner) {
        if fc["corner"].as_u64() != Some(c as u64) {
            notes.push(format!("the model chose corner {}, the computed facts say corner {c}", fc["corner"]));
        }
    }
    if let (Some(r), Some(sp)) = (answer.get("consistency").and_then(|x| x["rating"].as_str()), clean_spread(s)) {
        if !rating_fits(r, sp) {
            notes.push(format!("the model rates the laps \"{r}\", but a spread of {sp:.2} s is \"{}\"", consistency_band(sp)));
        }
    }
    notes
}

fn worst_corner_laps<'a>(s: &'a Session, v: &Verdicts) -> Option<(&'a crate::analysis::CornerLap, Vec<&'a crate::analysis::CornerLap>)> {
    let ((num, _), bi) = (v.worst_corner?, s.best?);
    let c = s.corners.iter().find(|c| c.num == num)?;
    let others = c.laps.iter().enumerate().filter(|(i, _)| *i != bi && s.laps[*i].clean()).map(|(_, cl)| cl).collect();
    Some((&c.laps[bi], others))
}

pub fn situation(s: &Session, v: &Verdicts) -> iq_books::Situation {
    let mut sit = iq_books::Situation::default();
    if v.worst_corner.is_some() {
        sit = sit.reference("The corner: phases").tag("line").tag("apex").tag("technique");
    }
    if let Some((b, others)) = worst_corner_laps(s, v) {
        let lift_moves = others.iter().any(|o| matches!((o.lift_at, b.lift_at), (Some(a), Some(bb)) if (a - bb).abs() > 10.0));
        let gear_differs = others.iter().any(|o| o.gear > 0 && o.gear != b.gear);
        let exit_slower = others.iter().any(|o| o.v_exit.is_finite() && b.v_exit.is_finite() && o.v_exit < b.v_exit - 1.0);
        if b.max_brake > 0.05 || others.iter().any(|o| o.max_brake > 0.05) {
            sit = sit.reference("Braking in detail").tag("braking");
        }
        if b.max_brake <= 0.05 || gear_differs || exit_slower {
            sit = sit.reference("Steering, throttle and gears").tag("smoothness").tag("traction");
        }
        if lift_moves {
            sit = sit.tag("precision");
        }
    }
    if let Some(sp) = clean_spread(s) {
        sit = sit.reference("Consistency, learning");
        sit = if sp <= 1.5 { sit.tag("consistency").tag("precision") } else { sit.tag("learning").tag("discipline") };
    }
    let offs = s.laps.iter().any(|l| !l.off_track_at.is_empty());
    let stops = s.laps.iter().any(|l| !l.stopped_at.is_empty());
    if offs || stops {
        sit = sit.reference("Slip angle").reference("Grip, load transfer").tag("overdriving").tag("concentration");
    }
    let comparable: Vec<&crate::analysis::Lap> = s.laps.iter().filter(|l| l.comparable).collect();
    let first_slowest = comparable.len() >= 3 && comparable.iter().all(|l| l.time <= comparable[0].time);
    if comparable.len() >= 10 {
        sit = sit.reference("Brake fade").reference("Tyres: temperature").tag("endurance").tag("mechanical sympathy");
    } else if first_slowest {
        sit = sit.reference("Tyres: temperature");
    }
    if let Some(bi) = s.best {
        if s.laps.len() >= 3 && bi * 3 >= s.laps.len() * 2 {
            sit = sit.tag("learning").tag("perseverance");
        }
    }
    sit.reference("Reading laps").reference("Phrases that carry a cause").reference("Period-car specifics")
}

#[derive(Debug, Clone, PartialEq)]
pub struct Built {
    pub request: AnalysisRequest,
    pub cache_key: String,
    pub books: Option<iq_books::Background>,
}

pub fn build_with_books(s: &Session, v: &Verdicts, t: Transcript, book: Option<&iq_books::Book>, recent: &[String], cfg: &iq_llm::Config) -> Built {
    let mut req = request(s, v, t);
    let cache_key = iq_books::cache::key(&req, &book.map(|x| x.hash()).unwrap_or_default(), PROMPT_VERSION, cfg);
    let sit = situation(s, v);
    let cap = iq_books::chars_for_tokens(REFERENCE_CAP_TOKENS);
    let books = iq_books::attach(&mut req, "racing", book, &sit, recent, cap, iq_books::max_background_chars(cfg));
    if books.as_ref().is_some_and(|x| !x.culture_used.is_empty()) {
        if let Some(q) = req.questions.iter_mut().find(|q| q.id == "summary") {
            q.text.push_str(SUMMARY_CULTURE);
        }
    }
    Built { request: req, cache_key, books }
}

pub fn build_for(s: &Session, v: &Verdicts, t: Transcript, cfg: &iq_llm::Config) -> Built {
    build_with_books(s, v, t, iq_books::Book::for_topic(BOOK_TOPIC).as_ref(), &iq_books::culture::recent(BOOK_TOPIC), cfg)
}

pub fn note_used(b: &Built) {
    if let Some(x) = &b.books {
        iq_books::culture::record(BOOK_TOPIC, &x.culture_used);
    }
}

pub fn cache() -> Option<iq_books::cache::Cache> {
    iq_books::cache::Cache::for_game(CACHE_GAME)
}

pub fn ask_cached<E>(built: &Built, cache: Option<&iq_books::cache::Cache>, ask: impl FnOnce(&AnalysisRequest) -> Result<serde_json::Value, E>) -> (Result<serde_json::Value, E>, bool) {
    iq_books::cache::ask_cached(cache.filter(|_| !built.cache_key.is_empty()), &built.cache_key, || {
        let r = ask(&built.request);
        note_used(built);
        r
    })
}
