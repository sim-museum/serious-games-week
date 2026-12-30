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

