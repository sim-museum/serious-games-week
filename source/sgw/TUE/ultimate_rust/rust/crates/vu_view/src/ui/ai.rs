// SPDX-License-Identifier: MPL-2.0

use super::analysis::{Analysis, Info};
use super::Ui;
use iq_books::cache::Cache;
use iq_books::{Background, Book, Situation};
use iq_llm::{AnalysisRequest, Client, Config, LlmError, Queue, Question, Ticket, Transcript};
use serde_json::{json, Value};
use std::collections::BTreeSet;
use std::time::Instant;
use vu_sim::field;

pub const BOOK_TOPIC: &str = "ultimate";
pub const CACHE_GAME: &str = "ultimate";
pub const PROMPT_VERSION: &str = "ultimate-ai-2";
pub const REFERENCE_CAP_TOKENS: usize = 2500;
pub const KEY_A: i64 = 65;
pub const LABEL: &str = "Ask the AI";
pub const ASK: iq_pad::hints::Ctl = iq_pad::hints::Ctl::new("Alt+A", "D-pad right");

pub fn hint(kind: iq_pad::InputKind) -> String {
    format!("Ask the AI: {}", iq_pad::hints::hint(&ASK, kind))
}

const ROLE: &str = "You are an experienced ultimate coach (ultimate: the flying-disc team sport, seven players a side, \
self-officiated) talking to a keen club player during a pause in a game. The game program froze one moment and computed \
the facts below: the score, who has the disc and where, the stall count, the throw options with how many metres each \
gains and how far each receiver is from the nearest defender, the moves it suggests with their values, and where every \
player stands. Use ONLY these facts. Never invent players, player numbers, distances, scores, counts or options that are \
not in the facts; refer to a player by the number written in the facts, as #7. Do not name real people, teams or \
organisations unless a CULTURE entry given below truly fits this moment. Speak plainly, in short sentences of plain \
international English, with a calm and encouraging coach's tone. Be brief and to the point, in the words ultimate \
players use (handler, cutter, stack, the force, the mark, a break throw, a huck, a dump, the stall count) where the \
facts support them. Answer each question with the exact JSON shape requested.";

const PRACTICE_CULTURE: &str = " If an entry of the CULTURE section truly fits this moment, you may add one short clause \
that ties it to the moment, following its rules of use.";

#[derive(Debug, Clone)]
pub struct Built {
    pub request: AnalysisRequest,
    pub cache_key: String,
    pub books: Option<Background>,
    pub players: BTreeSet<i64>,
    pub options: BTreeSet<i64>,
    pub numbers: BTreeSet<String>,
    pub chosen: i64,
}

fn yours(i: &Info, team: i64) -> &'static str {
    if team == i.team { "your team" } else { "the other team" }
}

fn metres(x: f64) -> i64 {
    x.round() as i64
}

fn place(i: &Info, x: f32, z: f32) -> String {
    let to_line = field::GOAL_LINE - x as f64 * i.dir.signum() as f64;
    let depth = if to_line < 0.0 {
        format!("in the end zone your team attacks, {} m past its goal line", metres(-to_line))
    } else if to_line > 2.0 * field::GOAL_LINE {
        format!("in the end zone your team defends, {} m deep", metres(to_line - 2.0 * field::GOAL_LINE))
    } else {
        format!("{} m from the goal line your team attacks", metres(to_line))
    };
    let in_from = field::HALF_W - (z as f64).abs();
    let across = if in_from >= field::HALF_W * 2.0 / 3.0 { "in the middle of the field".to_string() } else { format!("{} m in from a sideline", metres(in_from.max(0.0))) };
    let side = match i.holder_at {
        Some(h) if in_from < field::HALF_W * 2.0 / 3.0 && h.y.abs() > 2.0 => {
            if (h.y > 0.0) == (z > 0.0) { ", on the disc's side" } else { ", on the far side from the disc" }
        }
        _ => "",
    };
    format!("{depth}, {across}{side}")
}

pub fn build(i: &Info, good: &[&super::analysis::Mv], chosen: i64) -> Built {
    let side = if i.on_offence { "on offence" } else { "on defence" };
    let mut t = Transcript::new("Ultimate", "seven a side, self-officiated; a field 100 m long and 37 m wide with 18 m end zones")
        .player("Your team", format!("{} ({side})", i.names[0]))
        .player("The other team", i.names[1].clone());
    t = t.note(format!("Score: {} {}, {} {}.", i.names[0], i.score[0], i.names[1], i.score[1]));
    t = t.note(format!("Your team is {side}."));
    let holder = i.players.iter().find(|p| p.holder);
    t = t.note(match holder {
        Some(p) => format!("Who has the disc: #{} of {}.", p.number, yours(i, p.team)),
        None => "Who has the disc: nobody holds it at this moment (it is in the air or on the ground).".to_string(),
    });
    if let Some(g) = i.to_goal {
        t = t.note(format!(
            "Where the disc is: {} m from the goal line its thrower attacks, {} m from the nearer sideline.",
            metres(g.max(0.0)),
            metres(i.sideline.max(0.0))
        ));
    }
    t = t.note(if i.stall > 0 { format!("Stall count: {}.", i.stall) } else { "Stall count: not started.".to_string() });
    if !i.play.is_empty() {
        t = t.note(format!("The offence's structure: {} stack.", i.play));
    }
    if !i.defence.is_empty() {
        let force = if i.defence == "person" && !i.force.is_empty() { format!(", forcing {}", i.force) } else { String::new() };
        t = t.note(format!("The defence: {}{force}.", i.defence));
    }
    t = t.note(if i.wind.is_empty() { "Wind: calm.".to_string() } else { format!("Wind: {} for the offence.", i.wind) });
    t = t.note("Throw option lanes: open (the receiver is free), tight (a defender is close), covered (a defender is in the lane). Gain is metres upfield for the thrower's team; separation is the receiver's distance from the nearest defender.");

    let mut players: BTreeSet<i64> = i.players.iter().map(|p| p.number).collect();
    let mut options: BTreeSet<i64> = i.options.iter().map(|o| o.number).collect();
    if let Some(h) = holder {
        options.insert(h.number);
    }
    let whose = if i.holder_team == i.team { "your thrower" } else { "their thrower (the danger to your team)" };
    let mut opt_events = vec![];
    for o in &i.options {
        let gain = if o.gain >= 0 { format!("+{} m upfield", o.gain) } else { format!("{} m (backwards)", o.gain) };
        let sep = format!("{} m from the nearest defender", metres(o.sep));
        let mut facts: Vec<(&str, &str)> = vec![("lane", o.kind.as_str()), ("gain", gain.as_str()), ("separation", sep.as_str())];
        if o.brk {
            facts.push(("break throw", "yes, it beats the force"));
        }
        opt_events.push(t.event(format!("Throw option of {whose}: to #{}", o.number), &facts));
    }
    if i.options.is_empty() {
        t = t.note("Throw options: none listed at this moment.");
    }
    let top = good.first().map_or(0.0, |m| m.value);
    let mut chosen_event = 0;
    for m in good {
        let rel = if top > 0.0 { format!("{} of 100 (the best move here is 100)", metres(m.value / top * 100.0)) } else { format!("{:.1}", m.value) };
        let mut facts: Vec<(&str, &str)> = vec![("value", rel.as_str())];
        if m.number == chosen {
            facts.push(("chosen", "this is the move chosen on the screen"));
        }
        let n = t.event(format!("Suggested move for your #{}: {}", m.number, m.text), &facts);
        if m.number == chosen {
            chosen_event = n;
        }
        players.insert(m.number);
    }
    for (h, text) in &i.ideas {
        t.event(format!("The program's advice: {h}"), &[("detail", text.as_str())]);
    }
    for p in &i.players {
        let role = if p.role.is_empty() { String::new() } else { format!(", {}", p.role) };
        let disc = if p.holder { ", has the disc" } else { "" };
        let sees = if p.team != i.holder_team && p.role != "mark" && !p.sees { ", has lost sight of her player" } else { "" };
        t.event(format!("Player #{} ({}{role}{disc}{sees}): {}", p.number, yours(i, p.team), place(i, p.x, p.z)), &[]);
    }

    let s = json!({"type": "string"});
    let qs = vec![
        Question::new("situation", "In one or two short sentences, say what is happening at this moment: the score, who has the disc and where, and what the defence is doing.", s.clone()),
        Question::new(
            "best_option",
            "Which throw option or suggested move is the best choice here, and why? Name the player by the number in the facts (as #7). One or two short sentences.",
            s.clone(),
        )
        .about(&opt_events),
        Question::new(
            "chosen_move",
            "Comment on the move chosen on the screen: is it a good idea here, and what must the player do to make it work? One or two short sentences. If no move is chosen, say what your team should do next.",
            s.clone(),
        )
        .about(&if chosen_event > 0 { vec![chosen_event] } else { vec![] }),
        Question::new("watch_for", "What is the main risk at this moment (a covered lane, the stall count, the sideline, the wind, a defender who lost sight)? One sentence.", s.clone()),
        Question::new("practice_point", "Give ONE concrete thing to practise, in one short sentence, based on this moment.", s),
    ];
    let request = AnalysisRequest::new(ROLE, t, qs);
    let numbers = numbers_in(&request.transcript.render());
    Built { request, cache_key: String::new(), books: None, players, options, numbers, chosen }
}

pub fn situation(i: &Info) -> Situation {
    let mut s = Situation::default();
    let zone = i.defence.contains("zone");
    let long = i.options.iter().any(|o| o.gain >= 25);
    if i.on_offence {
        if zone {
            s = s.reference("Zone offence").tag("quick short passing").tag("narrow-space handler play");
        }
        if i.stall >= 5 {
            s = s.reference("Handlers and resets").tag("discipline").tag("consistency");
        }
        s = s.reference("Cutting and flow").tag("offensive flow").tag("cutting");
        if i.play.contains("horizontal") {
            s = s.tag("horizontal stack");
        }
        s = s.reference("Stack structures");
    } else {
        s = if zone { s.reference("Zone defence") } else { s.reference("Marking and the force").reference("Person defence downfield") };
        s = s.tag("defence").tag("interception");
        if i.force.contains("middle") {
            s = s.tag("force middle");
        }
    }
    if long || i.options.iter().any(|o| o.brk) {
        s = s.reference("Throwing and catching in context");
    }
    if long {
        s = s.tag("huck").tag("big moments");
    }
    if (i.score[0] - i.score[1]).abs() <= 1 && i.score[0] + i.score[1] >= 10 {
        s = s.tag("big moments");
    }
    if i.score[0] < i.score[1] {
        s = s.tag("underdog");
    }
    if i.to_goal.is_some_and(|g| g < 20.0) {
        s = s.tag("scoring");
    }
    s
}

pub fn build_with_books(i: &Info, good: &[&super::analysis::Mv], chosen: i64, book: Option<&Book>, recent: &[String], cfg: &Config) -> Built {
    let mut b = build(i, good, chosen);
    b.cache_key = iq_books::cache::key(&b.request, &book.map(|x| x.hash()).unwrap_or_default(), PROMPT_VERSION, cfg);
    let cap = iq_books::chars_for_tokens(REFERENCE_CAP_TOKENS);
    b.books = iq_books::attach(&mut b.request, BOOK_TOPIC, book, &situation(i), recent, cap, iq_books::max_background_chars(cfg));
    if let Some(bg) = b.books.as_ref().filter(|x| !x.culture_used.is_empty()) {
        if let Some(q) = b.request.questions.iter_mut().find(|q| q.id == "practice_point") {
            q.text.push_str(PRACTICE_CULTURE);
        }
        if let Some(c) = bg.text.find("=== CULTURE ===") {
            b.numbers.extend(numbers_in(&bg.text[c..]));
        }
    }
    b
}

pub fn note_used(b: &Built) {
    if let Some(x) = &b.books {
        iq_books::culture::record(BOOK_TOPIC, &x.culture_used);
    }
}

pub fn numbers_in(text: &str) -> BTreeSet<String> {
    let c: Vec<char> = text.chars().collect();
    let mut out = BTreeSet::new();
    let mut i = 0;
    while i < c.len() {
        if c[i].is_ascii_digit() && (i == 0 || !c[i - 1].is_alphanumeric()) {
            let s = i;
            while i < c.len() && c[i].is_ascii_digit() {
                i += 1;
            }
            if i + 1 < c.len() && c[i] == '.' && c[i + 1].is_ascii_digit() {
                i += 1;
                while i < c.len() && c[i].is_ascii_digit() {
                    i += 1;
                }
            }
            out.insert(c[s..i].iter().collect::<String>());
        } else {
            i += 1;
        }
    }
    out
}

fn sentences(text: &str) -> Vec<String> {
    let mut out = vec![];
    let mut cur = String::new();
    let mut it = text.chars().peekable();
    while let Some(ch) = it.next() {
        cur.push(ch);
        if matches!(ch, '.' | '!' | '?') && it.peek().is_none_or(|n| n.is_whitespace()) {
            out.push(cur.trim().to_string());
            cur.clear();
        }
    }
    if !cur.trim().is_empty() {
        out.push(cur.trim().to_string());
    }
    out.into_iter().filter(|s| !s.is_empty()).collect()
}

fn named_players(s: &str) -> Vec<i64> {
    let lower = s.to_lowercase();
    let mut out = vec![];
    let c: Vec<char> = lower.chars().collect();
    for (i, ch) in c.iter().enumerate() {
        if *ch == '#' {
            let n: String = c[i + 1..].iter().take_while(|d| d.is_ascii_digit()).collect();
            if let Ok(v) = n.parse() {
                out.push(v);
            }
        }
    }
    let words: Vec<&str> = lower.split(|ch: char| !ch.is_alphanumeric()).filter(|w| !w.is_empty()).collect();
    for w in words.windows(2) {
        if ["number", "player", "no"].contains(&w[0]) {
            if let Ok(v) = w[1].parse() {
                out.push(v);
            }
        }
    }
    out
}

pub fn fault(b: &Built, s: &str) -> Option<String> {
    let named = named_players(s);
    if let Some(p) = named.iter().find(|p| !b.players.contains(p)) {
        return Some(format!("player #{p} is not in the facts"));
    }
    let lower = s.to_lowercase();
    let about_a_throw = lower.split(|ch: char| !ch.is_alphanumeric()).any(|w| ["throw", "throws", "pass", "passes", "option", "options", "huck"].contains(&w));
    if about_a_throw && !b.options.is_empty() {
        if let Some(p) = named.iter().find(|p| !b.options.contains(p) && **p != b.chosen) {
            return Some(format!("#{p} is not one of the throw options"));
        }
    }
    for n in numbers_in(s) {
        let whole = n.strip_suffix(".0").unwrap_or(&n);
        if !b.numbers.contains(&n) && !b.numbers.contains(whole) {
            return Some(format!("the number {n} is not in the facts"));
        }
    }
    None
}

fn most_sentences(id: &str) -> usize {
    if matches!(id, "watch_for" | "practice_point") { 1 } else { 2 }
}
pub const ANSWER_CHARS: usize = iq_llm::brief::NOTE_CHARS;

pub fn check(b: &Built, answers: &Value) -> (Vec<(String, String)>, Vec<String>) {
    let mut kept = vec![];
    let mut dropped = vec![];
    for q in &b.request.questions {
        let text = answers[&q.id].as_str().unwrap_or("").trim();
        let mut ok: Vec<String> = vec![];
        let mut chars = 0;
        for s in sentences(text) {
            if ok.len() == most_sentences(&q.id) {
                break;
            }
            match fault(b, &s) {
                None if chars + s.chars().count() + 1 > ANSWER_CHARS => break,
                None => {
                    chars += s.chars().count() + 1;
                    ok.push(s)
                }
                Some(why) => dropped.push(format!("{}: left out ({why}): {s}", q.id)),
            }
        }
        if !ok.is_empty() {
            kept.push((q.id.clone(), ok.join(" ")));
        }
    }
    (kept, dropped)
}

fn heading(id: &str) -> &'static str {
    match id {
        "situation" => "What is happening",
        "best_option" => "The best option",
        "chosen_move" => "Your chosen move",
        "watch_for" => "Watch out for",
        _ => "Practise",
    }
}

pub fn render(b: &Built, answers: &Value) -> String {
    let (kept, dropped) = check(b, answers);
    let mut out = String::new();
    for (id, text) in &kept {
        out.push_str(&format!("{}: {text}\n", heading(id)));
    }
    if kept.is_empty() {
        out.push_str("The answer did not keep to the facts of this moment, so nothing of it is shown.\n");
    }
    if !dropped.is_empty() {
        let n = dropped.len();
        out.push_str(&format!("({n} sentence{} left out: {} a number or a player not in the facts)\n", if n == 1 { "" } else { "s" }, if n == 1 { "it named" } else { "they named" }));
    }
    out
}

pub fn error_text(e: &LlmError, cfg: &Config) -> String {
    match e {
        LlmError::Cancelled => "The question to the AI was cancelled.".to_string(),
        other => format!("The AI is not available. {}", cfg.plain_error(other)).replace('\n', " "),
    }
}

#[derive(Clone, Debug, PartialEq)]
pub enum State {
    Waiting,
    Answer(String),
    Failed(String),
}

pub struct Panel {
    pub state: State,
    pub built: Built,
    ticket: Option<Ticket>,
    cfg: Config,
    cache: Option<Cache>,
    pub started: Instant,
    pub from_cache: bool,
}

impl Drop for Panel {
    fn drop(&mut self) {
        if let Some(t) = &self.ticket {
            t.cancel();
        }
    }
}

#[derive(Default)]
pub struct AiSide {
    queue: Option<(Config, Queue)>,
    pub config: Option<Config>,
    pub cache: Option<Option<Cache>>,
    pub book: Option<Option<Book>>,
    pub sent: usize,
}

impl AiSide {
    fn queue_for(&mut self, cfg: &Config) -> &Queue {
        if self.queue.as_ref().is_none_or(|(c, _)| c != cfg) {
            self.queue = Some((cfg.clone(), Queue::new(Client::new(cfg.clone()))));
        }
        &self.queue.as_ref().unwrap().1
    }
}

pub fn waiting(a: &Analysis) -> bool {
    a.ai.as_ref().is_some_and(|p| p.state == State::Waiting)
}

pub fn toggle(ui: &mut Ui) {
    let Some(a) = ui.analysis.as_mut() else { return };
    if a.ai.is_some() {
        let was_waiting = waiting(a);
        a.ai = None;
        if was_waiting {
            ui.say("Ask the AI: cancelled");
        }
        return;
    }
    ask(ui);
}

pub fn cancel(ui: &mut Ui) -> bool {
    let Some(a) = ui.analysis.as_mut() else { return false };
    if !waiting(a) {
        return false;
    }
    a.ai = None;
    ui.say("Ask the AI: cancelled");
    true
}

pub fn ask(ui: &mut Ui) {
    let Some(a) = ui.analysis.as_ref() else { return };
    let cfg = ui.ai.config.clone().unwrap_or_else(Config::load);
    let book = match &ui.ai.book {
        Some(b) => b.clone(),
        None => Book::for_topic(BOOK_TOPIC),
    };
    let good = a.good();
    let built = build_with_books(&a.info, &good, a.picked_number(), book.as_ref(), &iq_books::culture::recent(BOOK_TOPIC), &cfg);
    let cache = match &ui.ai.cache {
        Some(c) => c.clone(),
        None => Cache::for_game(CACHE_GAME),
    };
    let (ticket, from_cache) = match cache.as_ref().and_then(|c| c.load(&built.cache_key)) {
        Some(v) => (Ticket::ready(Ok(v)), true),
        None => {
            note_used(&built);
            ui.ai.sent += 1;
            (ui.ai.queue_for(&cfg).submit(built.request.clone()), false)
        }
    };
    let p = Panel { state: State::Waiting, built, ticket: Some(ticket), cfg, cache, started: Instant::now(), from_cache };
    if let Some(a) = ui.analysis.as_mut() {
        a.ai = Some(p);
    }
    poll(ui);
}

pub fn poll(ui: &mut Ui) -> bool {
    let Some(p) = ui.analysis.as_mut().and_then(|a| a.ai.as_mut()) else { return false };
    let Some(r) = p.ticket.as_ref().and_then(|t| t.try_result()) else { return false };
    p.ticket = None;
    p.state = match r {
        Ok(v) => {
            if !p.from_cache {
                if let Some(c) = &p.cache {
                    let _ = c.store(&p.built.cache_key, &v);
                }
            }
            let saved = if p.from_cache { ", a saved answer" } else { "" };
            State::Answer(format!("{}written by: {}{saved}", render(&p.built, &v), p.cfg.current_backend().writer()))
        }
        Err(e) => State::Failed(error_text(&e, &p.cfg)),
    };
    true
}

pub fn lines(p: &Panel, kind: iq_pad::InputKind) -> Vec<String> {
    let ask = iq_pad::hints::hint(&ASK, kind);
    let cancel = iq_pad::hints::hint(&iq_pad::hints::act::BACK, kind);
    match &p.state {
        State::Waiting => {
            let who = match p.cfg.current_backend() {
                iq_llm::Backend::Local => "the local model",
                iq_llm::Backend::Online => "the online model",
                iq_llm::Backend::None => "no model",
            };
            vec![format!("Asking {who}... {} s", p.started.elapsed().as_secs()), format!("{ask} or {cancel}: cancel")]
        }
        State::Answer(t) => t.lines().map(str::to_string).chain([format!("{ask}: put it away")]).collect(),
        State::Failed(t) => vec![t.clone()],
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use crate::input::MenuEv;
    use crate::ui::analysis::{Mv, Opt, Pl};
    use crate::ui::{Ctx, Ui};
    use bevy::prelude::Vec2;
    use std::io::{Read, Write};
    use std::net::TcpListener;
    use std::path::PathBuf;
    use std::sync::{Arc, Mutex};
    use std::time::Duration;

    const BANNED: &[u64] = &[
        0xc33c9fb83ca11fa3,
        0x6123360f05c90e70,
        0x5919b8ef667d4919,
        0x132cc1887ec34b91,
        0x973676560563b0e3,
        0x53a2b234ae9ad533,
        0xed90633b1b5158c1,
        0xd760999f862122c0,
        0x4532a03a217ba1d5,
        0x55fa4bb2c3f51677,
        0xdae339dff96d5a88,
        0x5dfd56842637c993,
        0x7af0ced94811b20e,
        0x07fe5819175eb8ab,
        0xb57fab799b5f2f41,
        0xd2f68e076464f6cb,
        0xcba46b3aeca5e985,
        0xbc9d9660763bcc6f,
        0xea3d564762557630,
        0x7d7df9e2ef1ac645,
        0x36472406eedc9d77,
        0x11dfc83a53463081,
        0x3f504718de988cd6,
        0x99bbc1d19e817a04,
        0x20f8c219253bb2f3,
        0x903046f72292605e,
        0x3ee189e24ef96a91,
        0xc7608c02d0c48fa4,
        0xb91676ab15975f7b,
        0x3731aef248092d13,
        0xe75b7c725d232686,
        0x489ca5c8acfaad10,
        0x8d81292b6f45586d,
        0x92503928246749df,
        0x0a76f840c67839d9,
        0x7feebe8c91fd758e,
        0x9d9f088fea086b82,
        0xab14861bfd067435,
        0x08f121bab4b51514,
        0xf4aea83b1ea82d4d,
        0xa02d473f0a8a5b3f,
        0xe91d733d60dfe726,
        0xbbd66654c0cc4fe0,
        0xa332abc279ec2760,
        0xc4122851847377d1,
        0x4c9ff5017e496880,
        0xa073b8319511111c,
        0x8a2bbf3d2070845e,
        0x6f1f456db1300059,
        0x189378a8d6c00423,
        0x896fdc5c6520d3ed,
        0x5d4149847b2bb076,
        0xb10c99662efbff3f,
    0x9d7d8eabd2e9dcf2,    ];

    fn fnv1a(s: &str) -> u64 {
        let mut h: u64 = 0xcbf29ce484222325;
        for b in s.bytes() {
            h ^= b as u64;
            h = h.wrapping_mul(0x100000001b3);
        }
        h
    }

    fn name_hits(dir: &std::path::Path) -> Vec<(String, usize, u64)> {
        let mut hits = vec![];
        for file in ["framework.md", "reference.md", "culture.md"] {
            let text = std::fs::read_to_string(dir.join(file)).unwrap().to_lowercase();
            let words: Vec<&str> = text.split(|c: char| !c.is_alphanumeric()).filter(|w| !w.is_empty()).collect();
            for i in 0..words.len() {
                let mut grams = vec![words[i].to_string()];
                if i + 1 < words.len() {
                    grams.push(format!("{} {}", words[i], words[i + 1]));
                }
                if i + 2 < words.len() {
                    grams.push(format!("{} {} {}", words[i], words[i + 1], words[i + 2]));
                }
                for g in grams {
                    let h = fnv1a(&g);
                    if BANNED.contains(&h) {
                        hits.push((file.to_string(), i, h));
                    }
                }
            }
        }
        hits
    }

    #[test]
    fn no_company_or_product_names_in_the_ultimate_book_files() {
        if let Ok(d) = std::env::var("VU_BOOKS_GUARD_DIR") {
            println!("guard hits in {d}: {}", name_hits(std::path::Path::new(&d)).len());
        }
        let dir = books_root().join("ultimate");
        let mut names: Vec<String> = std::fs::read_dir(&dir).unwrap().map(|e| e.unwrap().file_name().to_string_lossy().into_owned()).collect();
        names.sort();
        assert_eq!(names, ["culture.md", "framework.md", "reference.md"], "only the three book files");
        let hits = name_hits(&dir);
        println!("guard hits in rust/data/books/ultimate: {}", hits.len());
        assert!(hits.is_empty(), "company or product names in the Ultimate book files: {hits:?}");
        assert!(fnv1a("") == 0xcbf29ce484222325 && fnv1a("a") == 0xaf63dc4c8601ec8c, "the FNV-1a 64-bit reference values");
    }

    pub(crate) fn sample_info() -> Info {
        let mut players = vec![];
        for (k, n) in [4i64, 7, 11, 13, 21, 23, 30].iter().enumerate() {
            players.push(Pl { team: 0, number: *n, x: -10.0 + k as f32 * 5.0, z: -12.0 + k as f32 * 4.0, holder: k == 0, role: if k < 3 { "handler".into() } else { "cutter".into() }, gaze: Vec2::ZERO, sees: true });
        }
        for (k, n) in [2i64, 5, 8, 9, 15, 17, 88].iter().enumerate() {
            players.push(Pl { team: 1, number: *n, x: -8.0 + k as f32 * 5.0, z: -10.0 + k as f32 * 4.0, holder: false, role: if k == 0 { "mark".into() } else { String::new() }, gaze: Vec2::new(1.0, 0.0), sees: k != 3 });
        }
        Info {
            team: 0,
            on_offence: true,
            score: [6, 7],
            names: ["Light".into(), "Dark".into()],
            stall: 6,
            defence: "person".into(),
            force: "forehand".into(),
            play: "vertical".into(),
            dir: 1.0,
            players,
            options: vec![
                Opt { number: 13, kind: "open".into(), gain: 12, sep: 6.4, brk: false },
                Opt { number: 7, kind: "tight".into(), gain: -3, sep: 2.1, brk: true },
                Opt { number: 30, kind: "covered".into(), gain: 31, sep: 0.8, brk: false },
            ],
            holder_team: 0,
            holder_at: Some(Vec2::new(-10.0, -12.0)),
            to_goal: Some(42.3),
            sideline: 6.5,
            wind: "light crosswind".into(),
            moves: vec![
                Mv { number: 4, text: "Throw to #13: open, +12 m, 6 m clear".into(), value: 5.0 },
                Mv { number: 21, text: "Cut under: 9 m of room there, her defender 3 m off now".into(), value: 4.0 },
                Mv { number: 11, text: "Hold your spot".into(), value: 1.0 },
            ],
            ideas: vec![("Reset early".into(), "Stall 6: the dump is behind you.".into())],
            drills: vec![("swings".into(), "Swings".into())],
        }
    }

    fn analysis() -> Analysis {
        Analysis { info: sample_info(), selected: 0, pick: 0, ai: None }
    }

    fn built(book: Option<&Book>, cfg: &Config) -> Built {
        let a = analysis();
        build_with_books(&a.info, &a.good(), a.picked_number(), book, &[], cfg)
    }

    fn books_root() -> PathBuf {
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../data/books")
    }
    fn ultimate_book() -> Book {
        Book::load("ultimate", &books_root().join("ultimate")).expect("rust/data/books/ultimate")
    }
    fn temp(name: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("vu_ai_{name}_{}_{:?}", std::process::id(), std::thread::current().id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        d
    }
    fn dead_local() -> Config {
        Config { base_url: "http://127.0.0.1:9/v1".into(), timeout_secs: 2, ..Config::default() }.with_backend(iq_llm::Backend::Local)
    }

    pub(crate) struct Stub {
        pub base_url: String,
        pub log: Arc<Mutex<Vec<(String, Value)>>>,
    }
    impl Stub {
        pub(crate) fn chats(&self) -> usize {
            self.log.lock().unwrap().iter().filter(|(p, _)| p.ends_with("chat/completions")).count()
        }
        pub(crate) fn sent_text(&self) -> String {
            let log = self.log.lock().unwrap();
            let chat = log.iter().find(|(p, _)| p.ends_with("chat/completions")).expect("a chat request");
            chat.1["messages"].as_array().unwrap().iter().map(|m| m["content"].as_str().unwrap_or("").to_string()).collect::<Vec<_>>().join("\n")
        }
    }

    pub(crate) fn stub(answer: Value) -> Stub {
        let l = TcpListener::bind("127.0.0.1:0").unwrap();
        let port = l.local_addr().unwrap().port();
        let log: Arc<Mutex<Vec<(String, Value)>>> = Arc::default();
        let lg = log.clone();
        std::thread::spawn(move || {
            for s in l.incoming() {
                let Ok(mut s) = s else { continue };
                let (lg, answer) = (lg.clone(), answer.clone());
                std::thread::spawn(move || {
                    let mut buf = Vec::new();
                    let mut tmp = [0u8; 4096];
                    let head_end = loop {
                        let n = s.read(&mut tmp).unwrap_or(0);
                        if n == 0 {
                            return;
                        }
                        buf.extend_from_slice(&tmp[..n]);
                        if let Some(p) = buf.windows(4).position(|w| w == b"\r\n\r\n") {
                            break p + 4;
                        }
                    };
                    let head = String::from_utf8_lossy(&buf[..head_end]).to_string();
                    let path = head.split_whitespace().nth(1).unwrap_or("").to_string();
                    let len = head.lines().find_map(|l| l.to_ascii_lowercase().strip_prefix("content-length:").map(|v| v.trim().parse::<usize>().unwrap())).unwrap_or(0);
                    while buf.len() < head_end + len {
                        let n = s.read(&mut tmp).unwrap_or(0);
                        if n == 0 {
                            break;
                        }
                        buf.extend_from_slice(&tmp[..n]);
                    }
                    let body: Value = serde_json::from_slice(&buf[head_end..]).unwrap_or(Value::Null);
                    lg.lock().unwrap().push((path.clone(), body));
                    let out = if path.ends_with("/models") {
                        json!({"object": "list", "data": [{"id": "stub"}]})
                    } else {
                        json!({"choices": [{"message": {"role": "assistant", "content": answer.to_string()}}]})
                    };
                    let text = out.to_string();
                    let _ = write!(s, "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{text}", text.len());
                });
            }
        });
        Stub { base_url: format!("http://127.0.0.1:{port}/v1"), log }
    }

    pub(crate) fn good_answer() -> Value {
        json!({
            "situation": "Light trail 6 to 7 and #4 has the disc with the stall at 6.",
            "best_option": "Throw to #13 in the open lane for 12 m. A huck to #99 is on too.",
            "chosen_move": "The throw to #13 is a sound choice; step out to the open side first.",
            "watch_for": "The stall count is high, so the dump must be ready.",
            "practice_point": "Practise early resets with a handler behind the disc."
        })
    }

    pub(crate) fn stub_cfg(s: &Stub) -> Config {
        Config { base_url: s.base_url.clone(), timeout_secs: 5, ..Config::default() }.with_backend(iq_llm::Backend::Local)
    }

    fn world() -> (Ui, crate::input::Human, crate::sim::Sim, crate::camera::CameraRig) {
        let cfg = crate::args::init(true);
        let mut ui = Ui::new(temp("ui"));
        ui.size = Vec2::new(1600.0, 900.0);
        (ui, crate::input::Human::new(cfg), crate::sim::build_sim(1), crate::camera::CameraRig::default())
    }

    fn settle(ui: &mut Ui, secs: u64) {
        let until = Instant::now() + Duration::from_secs(secs);
        while ui.analysis.as_ref().is_some_and(waiting) && Instant::now() < until {
            poll(ui);
            std::thread::sleep(Duration::from_millis(10));
        }
    }

    fn state(ui: &Ui) -> State {
        ui.analysis.as_ref().and_then(|a| a.ai.as_ref()).map(|p| p.state.clone()).expect("a panel")
    }

    #[test]
    fn the_facts_hold_the_score_the_disc_the_options_the_moves_and_the_places() {
        let cfg = dead_local();
        let b = built(None, &cfg);
        let p = b.request.prompt(&cfg);
        for want in [
            "Score: Light 6, Dark 7.",
            "Your team is on offence.",
            "Who has the disc: #4 of your team.",
            "42 m from the goal line its thrower attacks, 7 m from the nearer sideline",
            "Stall count: 6.",
            "vertical stack",
            "The defence: person, forcing forehand.",
            "Wind: light crosswind for the offence.",
            "Throw option of your thrower: to #13",
            "lane: open",
            "gain: +12 m upfield",
            "separation: 6 m from the nearest defender",
            "gain: -3 m (backwards)",
            "break throw: yes",
            "Suggested move for your #4: Throw to #13",
            "value: 100 of 100",
            "value: 80 of 100",
            "chosen: this is the move chosen on the screen",
            "Player #21 (your team, cutter):",
            "m from the goal line your team attacks",
            "Player #9 (the other team, has lost sight of her player)",
        ] {
            assert!(p.contains(want), "the prompt lacks {want:?}\n{p}");
        }
        assert!(!p.contains("Hold your spot"));
        for id in ["situation", "best_option", "chosen_move", "watch_for", "practice_point"] {
            assert!(b.request.questions.iter().any(|q| q.id == id), "question {id}");
        }
        assert!(b.request.system_role.contains("ONLY") && b.request.system_role.contains("coach"));
        assert!(b.books.is_none() && b.request.background.is_empty());
    }

    #[test]
    fn the_check_leaves_out_sentences_with_numbers_players_or_options_not_in_the_facts() {
        let b = built(None, &dead_local());
        assert_eq!(fault(&b, "Throw to #13 for 12 m."), None);
        assert_eq!(fault(&b, "The stall is at 6."), None);
        assert!(fault(&b, "A huck to #99 is on too.").unwrap().contains("#99"));
        assert!(fault(&b, "He is 57 m away.").unwrap().contains("57"));
        assert!(fault(&b, "Throw to #21 now.").unwrap().contains("not one of the throw options"), "#21 is a player, not an option");
        assert!(fault(&b, "Player 77 is free.").is_some());
        let (kept, dropped) = check(&b, &good_answer());
        assert_eq!(dropped.len(), 1, "{dropped:?}");
        assert!(dropped[0].starts_with("best_option") && dropped[0].contains("#99"));
        assert_eq!(kept.len(), 5);
        let text = render(&b, &good_answer());
        assert!(text.contains("The best option: Throw to #13 in the open lane for 12 m.") && !text.contains("#99"), "{text}");
        assert!(text.contains("(1 sentence left out"), "{text}");
    }

    #[test]
    fn a_long_answer_keeps_its_first_sentences() {
        let b = built(None, &dead_local());
        assert!(b.request.system_role.contains("Be brief") && b.request.system_role.contains("break throw"));
        let mut a = good_answer();
        a["situation"] = json!("The stall is at 6. Throw to #13 for 12 m. The defence is a person mark. More words follow.");
        a["watch_for"] = json!("The stall is at 6. Throw to #13 for 12 m.");
        let (kept, _) = check(&b, &a);
        let get = |id: &str| kept.iter().find(|(k, _)| k == id).map(|(_, t)| t.clone()).unwrap_or_default();
        assert_eq!(get("situation"), "The stall is at 6. Throw to #13 for 12 m.");
        assert_eq!(get("watch_for"), "The stall is at 6.");
    }

    #[test]
    fn the_book_background_framework_reference_within_the_cap_and_culture() {
        let (book, cfg) = (ultimate_book(), dead_local());
        let b = built(Some(&book), &cfg);
        let p = b.request.prompt(&cfg);
        let bg = b.books.as_ref().expect("a book");
        assert!(p.contains(book.framework.trim()), "the whole framework");
        assert!(bg.cut.is_empty(), "{:?}", bg.cut);
        let ref_chars: usize = iq_books::reference::parse(&book.reference).iter().filter(|s| bg.sections.contains(&s.heading)).map(|s| s.text.len() + 2).sum();
        assert!(!bg.sections.is_empty() && ref_chars <= iq_books::chars_for_tokens(REFERENCE_CAP_TOKENS), "{:?} {ref_chars}", bg.sections);
        assert!(bg.culture_used.len() <= iq_books::CULTURE_MAX, "{:?}", bg.culture_used);
        let (f, k, q) = (p.find("Score: Light").unwrap(), p.find("=== FRAMEWORK ===").unwrap(), p.find("QUESTIONS (answer only these").unwrap());
        assert!(f < k && k < q);
        println!(
            "prompt: {} chars (about {} tokens); facts {} chars; background {} chars: sections {:?}; culture {:?}; tags {:?}",
            p.len(),
            iq_llm::estimate_tokens(&p),
            b.request.transcript.render().len(),
            bg.text.len(),
            bg.sections,
            bg.culture_used,
            bg.tags_matched
        );
        let again = build_with_books(&analysis().info, &analysis().good(), 4, Some(&book), &bg.culture_used, &cfg);
        assert_eq!(again.cache_key, b.cache_key);
    }

    #[test]
    fn a_thin_culture_file_one_entry_or_none_fitting() {
        let book = ultimate_book();
        let cfg = dead_local();
        let rules = book.culture.split("\n## 1.").next().unwrap().to_string();
        let d = temp("thin1");
        std::fs::write(d.join("framework.md"), &book.framework).unwrap();
        std::fs::write(d.join("reference.md"), &book.reference).unwrap();
        std::fs::write(d.join("culture.md"), format!("{rules}\n## 3. People\n- **Someone** (era). A cutter. Tags: cutting, longevity. Tie: x.\n- **Nobody** (era). Tags: unrelated-tag. Tie: none.\n")).unwrap();
        let one = Book::load("ultimate", &d).unwrap();
        let b = built(Some(&one), &cfg);
        let bg = b.books.as_ref().unwrap();
        assert_eq!(bg.culture_used, ["Someone"]);
        let p = b.request.prompt(&cfg);
        assert!(p.contains("=== CULTURE ===") && p.contains("Someone") && !p.contains("Nobody"));
        assert!(b.request.questions.iter().find(|q| q.id == "practice_point").unwrap().text.contains("CULTURE section"));
        let d = temp("thin0");
        std::fs::write(d.join("framework.md"), &book.framework).unwrap();
        std::fs::write(d.join("culture.md"), format!("{rules}\n## 3. People\n- **Nobody** (era). Tags: unrelated-tag. Tie: none.\n")).unwrap();
        let none = Book::load("ultimate", &d).unwrap();
        let b = built(Some(&none), &cfg);
        let p = b.request.prompt(&cfg);
        assert!(b.books.as_ref().unwrap().culture_used.is_empty());
        assert!(p.contains("=== FRAMEWORK ===") && !p.contains("CULTURE") && !p.contains("Rules of use") && !p.contains("Nobody"));
        assert!(!b.request.questions.iter().any(|q| q.text.contains("CULTURE")));
        std::fs::write(d.join("culture.md"), "").unwrap();
        assert!(built(Some(&Book::load("ultimate", &d).unwrap()), &cfg).books.unwrap().culture_used.is_empty());
        std::fs::remove_file(d.join("culture.md")).unwrap();
        assert!(built(Some(&Book::load("ultimate", &d).unwrap()), &cfg).books.unwrap().culture_used.is_empty());
    }

    #[test]
    fn no_book_folder_gives_the_plain_prompt() {
        let cfg = dead_local();
        let gone = iq_books::data_dir_with("ultimate", &|k| (k == "SGW_BOOKS_DIR").then(|| "/nonexistent/books".to_string()), None);
        assert!(Book::load("ultimate", &gone).is_none());
        let a = analysis();
        let b = built(None, &cfg);
        let plain = build(&a.info, &a.good(), a.picked_number());
        assert!(b.books.is_none());
        assert_eq!(b.request.prompt(&cfg), plain.request.prompt(&cfg));
        assert!(!b.request.prompt(&cfg).contains("BACKGROUND FROM"));
    }

    #[test]
    fn the_whole_path_an_answer_then_a_cache_hit_with_no_model_call() {
        let s = stub(good_answer());
        let (mut ui, mut h, mut sim, mut cam) = world();
        let c = Ctx { h: &mut h, sim: &mut sim, cam: &mut cam };
        let _ = c;
        ui.ai.config = Some(stub_cfg(&s));
        ui.ai.cache = Some(Some(Cache::at(temp("cache"))));
        ui.ai.book = Some(Some(ultimate_book()));
        ui.analysis = Some(analysis());
        let t0 = Instant::now();
        toggle(&mut ui);
        assert!(t0.elapsed() < Duration::from_millis(500), "asking does not wait for the model");
        settle(&mut ui, 10);
        let State::Answer(text) = state(&ui) else { panic!("{:?}", state(&ui)) };
        assert!(text.contains("What is happening: Light trail 6 to 7") && text.contains("written by: local model"), "{text}");
        assert!(!text.contains("#99"));
        assert_eq!(s.chats(), 1);
        let sent = s.sent_text();
        assert!(sent.contains("Throw option of your thrower: to #13") && sent.contains("=== FRAMEWORK ===") && sent.contains("QUESTIONS"));
        assert_eq!(ui.ai.sent, 1);
        toggle(&mut ui);
        assert!(ui.analysis.as_ref().unwrap().ai.is_none());
        toggle(&mut ui);
        settle(&mut ui, 2);
        let State::Answer(again) = state(&ui) else { panic!() };
        assert!(again.contains("a saved answer"));
        assert_eq!(s.chats(), 1, "the cache hit made no model call");
        assert_eq!(ui.ai.sent, 1);
    }

    #[test]
    fn no_model_reachable_or_no_key_gives_one_plain_line_and_the_screen_works_on() {
        let (mut ui, mut h, mut sim, mut cam) = world();
        let mut c = Ctx { h: &mut h, sim: &mut sim, cam: &mut cam };
        ui.ai.cache = Some(None);
        ui.ai.book = Some(None);
        ui.ai.config = Some(dead_local());
        ui.analysis = Some(analysis());
        toggle(&mut ui);
        settle(&mut ui, 10);
        let State::Failed(line) = state(&ui) else { panic!("{:?}", state(&ui)) };
        assert!(line.starts_with("The AI is not available.") && line.contains("No local language model is running") && !line.contains('\n'), "{line}");
        let mut online = Config::default().with_backend(iq_llm::Backend::Online);
        online.online_url = "http://127.0.0.1:9".into();
        ui.ai.config = Some(online);
        toggle(&mut ui);
        toggle(&mut ui);
        settle(&mut ui, 5);
        let State::Failed(line) = state(&ui) else { panic!("{:?}", state(&ui)) };
        assert!(line.starts_with("The AI is not available.") && !line.contains('\n'), "{line}");
        let pick = ui.analysis.as_ref().unwrap().pick;
        ui.route_screen(&mut c, MenuEv::Btn { dev: 0, index: crate::bindings::jb::RIGHT_SHOULDER });
        assert_ne!(ui.analysis.as_ref().unwrap().pick, pick);
        ui.route_screen(&mut c, MenuEv::Btn { dev: 0, index: crate::bindings::jb::B });
        assert!(ui.analysis.is_none());
    }

    #[test]
    fn alt_a_asks_and_esc_cancels_the_wait_without_closing_the_screen() {
        let l = TcpListener::bind("127.0.0.1:0").unwrap();
        let port = l.local_addr().unwrap().port();
        let (mut ui, mut h, mut sim, mut cam) = world();
        let mut c = Ctx { h: &mut h, sim: &mut sim, cam: &mut cam };
        ui.ai.config = Some(Config { base_url: format!("http://127.0.0.1:{port}/v1"), timeout_secs: 30, ..Config::default() }.with_backend(iq_llm::Backend::Local));
        ui.ai.cache = Some(None);
        ui.ai.book = Some(None);
        ui.analysis = Some(analysis());
        assert!(!crate::padlayer::is_heading_letter('a'), "Alt+A opens no menu");
        let alt_a = MenuEv::Key { code: KEY_A, ctrl: false, shift: false, alt: true };
        ui.route(&mut c, alt_a.clone());
        assert!(waiting(ui.analysis.as_ref().unwrap()), "Alt+A asked");
        assert!(lines(ui.analysis.as_ref().unwrap().ai.as_ref().unwrap(), iq_pad::InputKind::KeyboardMouse)[0].starts_with("Asking the local model..."));
        ui.route(&mut c, MenuEv::Key { code: crate::ui::KEY_ESCAPE, ctrl: false, shift: false, alt: false });
        assert!(ui.analysis.as_ref().is_some_and(|a| a.ai.is_none()), "Esc cancelled the wait and the screen stayed");
        ui.route(&mut c, alt_a.clone());
        assert!(waiting(ui.analysis.as_ref().unwrap()));
        ui.route(&mut c, alt_a);
        assert!(ui.analysis.as_ref().is_some_and(|a| a.ai.is_none()), "Alt+A again cancelled");
        ui.route(&mut c, MenuEv::Key { code: KEY_A, ctrl: false, shift: false, alt: false });
        assert!(ui.analysis.as_ref().is_some_and(|a| a.ai.is_none()), "plain A does not ask");
        drop(l);
    }
}
