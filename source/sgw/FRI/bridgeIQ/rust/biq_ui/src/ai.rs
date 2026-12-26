// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use biq_core::ai_analysis as ai;
use biq_core::bidding_systems::get_system;
use biq_core::game::{bid_to_str, card_hint, Env, Game, Phase, Settings};
use biq_core::models::*;
use biq_core::pavlicek;
use biq_core::play::dd_cards::{self, Lost};
use iq_llm::{Client, Config, LlmError, Queue, Request, Ticket};
use serde_json::Value;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

#[derive(Clone, Debug, PartialEq)]
pub enum Outcome {
    Answer { text: String, attempts: u32 },
    NoModel(String),
    Failed(String),
    Cancelled,
}

pub struct Prepared {
    pub prompt: String,
    pub schema: Value,
    pub system: String,
    pub check: Box<dyn Fn(&Value) -> Vec<String> + Send>,
    pub render: Box<dyn Fn(&Value) -> String + Send>,
    pub fallback: Option<Box<dyn Fn(&str, &str) -> String + Send>>,
    pub books: Option<crate::ai_books::Plan>,
}

pub struct Job {
    pub title: String,
    pub wait_label: String,
    pub build: Box<dyn FnOnce() -> Prepared + Send>,
}

#[derive(Clone)]
pub struct Handle {
    cancelled: Arc<AtomicBool>,
    done: Arc<AtomicBool>,
    ticket: Arc<Mutex<Option<Ticket>>>,
}

impl Handle {
    pub fn cancel(&self) {
        self.cancelled.store(true, Ordering::SeqCst);
        if let Some(t) = self.ticket.lock().unwrap().as_ref() {
            t.cancel();
        }
    }
    pub fn is_done(&self) -> bool {
        self.done.load(Ordering::SeqCst)
    }
}

pub const ATTEMPTS: u32 = 3;

pub struct Ai {
    cfg: Config,
    queue: Arc<Queue>,
}

impl Ai {
    pub fn new(cfg: Config) -> Ai {
        let queue = Arc::new(Queue::new(Client::new(cfg.clone())));
        Ai { cfg, queue }
    }

    pub fn config(&self) -> &Config {
        &self.cfg
    }

    pub fn run(&self, job: Job, on_tick: impl Fn(u64) + Send + 'static, on_done: impl FnOnce(Outcome) + Send + 'static) -> Handle {
        let h = Handle { cancelled: Arc::new(AtomicBool::new(false)), done: Arc::new(AtomicBool::new(false)), ticket: Arc::new(Mutex::new(None)) };
        let (cfg, queue, hh) = (self.cfg.clone(), self.queue.clone(), h.clone());
        let tick_done = h.done.clone();
        std::thread::spawn(move || {
            let t0 = Instant::now();
            let mut last = 0;
            while !tick_done.load(Ordering::SeqCst) {
                std::thread::sleep(Duration::from_millis(100));
                let s = t0.elapsed().as_secs();
                if s != last && !tick_done.load(Ordering::SeqCst) {
                    last = s;
                    on_tick(s);
                }
            }
        });
        std::thread::spawn(move || {
            let (otx, orx) = std::sync::mpsc::channel();
            let hd = hh.clone();
            std::thread::spawn(move || {
                let o = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| drive(&cfg, &queue, job, &hd))).unwrap_or_else(|_| Outcome::Failed("the AI feature failed on this position".into()));
                let _ = otx.send(o);
            });
            let outcome = loop {
                match orx.recv_timeout(Duration::from_millis(20)) {
                    Ok(o) => break o,
                    Err(std::sync::mpsc::RecvTimeoutError::Timeout) => {
                        if hh.cancelled.load(Ordering::SeqCst) {
                            break Outcome::Cancelled;
                        }
                    }
                    Err(_) => break Outcome::Failed("the AI feature failed on this position".into()),
                }
            };
            hh.done.store(true, Ordering::SeqCst);
            on_done(outcome);
        });
        h
    }
}

pub const MODEL_MARK: &str = "{model}";

pub fn model_subject(b: iq_llm::Backend) -> &'static str {
    match b {
        iq_llm::Backend::Online => "The online model",
        iq_llm::Backend::Local => "The local model",
        iq_llm::Backend::None => "The model",
    }
}

pub fn with_model(text: &str, b: iq_llm::Backend) -> String {
    text.replace(MODEL_MARK, model_subject(b))
}

pub const AI_OFF: &str = "AI analysis is switched off in the settings.";

pub fn ai_off_text() -> String {
    format!("{AI_OFF}\n\n{}", iq_llm::Backend::None.setting_line())
}

pub fn no_model_for(b: iq_llm::Backend, why: &str) -> String {
    match b {
        iq_llm::Backend::Local => ai::no_model_text(why),
        iq_llm::Backend::Online if why.starts_with("No online model key") || why.starts_with("The online model") => why.to_string(),
        iq_llm::Backend::Online => format!("The online model could not be reached (check the network connection): {why}"),
        iq_llm::Backend::None => ai_off_text(),
    }
}

pub fn failed_text(b: iq_llm::Backend, e: &str) -> String {
    let net = e.contains("unreachable") || e.contains("timed out");
    match b {
        iq_llm::Backend::Online if net => format!("The online model could not be reached (check the network connection).\n\n{e}"),
        iq_llm::Backend::None => ai_off_text(),
        _ => format!("{} did not answer.\n\n{e}", model_subject(b)),
    }
}

#[cfg(test)]
mod model_words {
    use super::*;
    use iq_llm::Backend;

    #[test]
    fn texts_follow_the_backend() {
        let w = format!("{MODEL_MARK} is comparing the two rooms...");
        assert_eq!(with_model(&w, Backend::Online), "The online model is comparing the two rooms...");
        assert_eq!(with_model(&w, Backend::Local), "The local model is comparing the two rooms...");
        assert_eq!(with_model(&w, Backend::None), "The model is comparing the two rooms...");
        assert!(no_model_for(Backend::Local, "refused").starts_with("No local model: "));
        let k = no_model_for(Backend::Online, "No online model key: put the key in ...");
        assert!(k.starts_with("No online model key") && !k.contains("local"));
        let n = no_model_for(Backend::Online, "LLM server unreachable: refused");
        assert!(n.contains("online model could not be reached") && n.contains("network"), "{n}");
        assert!(no_model_for(Backend::None, "x").starts_with("AI analysis is switched off in the settings."));
        assert!(failed_text(Backend::Online, "LLM server unreachable: dns").contains("check the network connection"));
        assert!(failed_text(Backend::Online, "unexpected LLM reply: x").starts_with("The online model did not answer."));
        assert!(failed_text(Backend::Local, "LLM request timed out").starts_with("The local model did not answer."));
        for b in Backend::ALL {
            for t in [no_model_for(b, "why"), failed_text(b, "why"), with_model(MODEL_MARK, b), ai_off_text()] {
                assert!(!t.to_lowercase().contains("claude") && !t.to_lowercase().contains("ollama"), "{t}");
                if b == Backend::Online {
                    assert!(!t.contains("local model"), "{t}");
                }
            }
        }
    }
}

fn join_errs(errs: &[String]) -> String {
    errs.iter().take(8).cloned().collect::<Vec<_>>().join("; ")
}

fn drive(cfg: &Config, queue: &Queue, job: Job, h: &Handle) -> Outcome {
    let st = Client::new(cfg.clone()).status();
    if !st.reachable || st.chosen_model.is_none() {
        let why = st.error.unwrap_or_else(|| format!("the model server at {} is not reachable", cfg.base_url));
        return Outcome::NoModel(no_model_for(cfg.current_backend(), &why));
    }
    if h.cancelled.load(Ordering::SeqCst) {
        return Outcome::Cancelled;
    }
    let p = (job.build)();
    let books = p.books.as_ref().map(|b| crate::ai_books::Run::start(&p.prompt, b.at, &p.system, &p.schema, &b.situation, cfg));
    if let Some(v) = books.as_ref().and_then(|b| b.cached()) {
        let mut errs = ai::validate(&v, &p.schema, "answer");
        errs.extend((p.check)(&v));
        if errs.is_empty() {
            if let Ok(t) = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| (p.render)(&v))) {
                return Outcome::Answer { text: t, attempts: 0 };
            }
        }
    }
    let mut prompt = books.as_ref().map(|b| b.applied.prompt.clone()).unwrap_or_else(|| p.prompt.clone());
    let mut last = String::new();
    let mut last_reply = String::new();
    for _attempt in 1..=ATTEMPTS {
        if h.cancelled.load(Ordering::SeqCst) {
            return Outcome::Cancelled;
        }
        let mut req = Request::new(prompt.clone(), p.schema.clone()).with_system(p.system.clone());
        req.max_retries = 0;
        let ticket = queue.submit(req);
        *h.ticket.lock().unwrap() = Some(ticket.clone());
        if h.cancelled.load(Ordering::SeqCst) {
            ticket.cancel();
        }
        let r = ticket.wait();
        if _attempt == 1 {
            if let Some(b) = &books {
                b.asked();
            }
        }
        let (reply, errs) = match r {
            Err(LlmError::Cancelled) => return Outcome::Cancelled,
            Err(LlmError::Invalid { reason, last_reply, .. }) => (last_reply, vec![reason]),
            Err(e) => return Outcome::Failed(cfg.plain_error(&e)),
            Ok(v) => {
                let mut errs = ai::validate(&v, &p.schema, "answer");
                errs.extend((p.check)(&v));
                if errs.is_empty() {
                    let text = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| (p.render)(&v)));
                    if let (Some(b), Ok(_)) = (&books, &text) {
                        b.store(&v);
                    }
                    return match text {
                        Ok(t) => Outcome::Answer { text: t, attempts: _attempt },
                        Err(_) => Outcome::Failed("the answer could not be shown".into()),
                    };
                }
                (v.to_string(), errs)
            }
        };
        last = join_errs(&errs);
        last_reply = reply.clone();
        prompt = format!("{prompt}\n\nYour answer was:\n{reply}\nThat answer is not valid: {last}. Answer again with the corrected JSON object only.");
    }
    if let Some(fb) = &p.fallback {
        let shown = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| fb(&last_reply, &last)));
        if let Ok(t) = shown {
            return Outcome::Answer { text: t, attempts: ATTEMPTS };
        }
    }
    Outcome::Failed(format!("the model's answer did not fit after {ATTEMPTS} tries ({last})"))
}

pub fn signalling_text(st: &Settings) -> String {
    let body = if !st.signalling {
        "  \u{2022} Both pairs (no signalling agreement): the defenders' spot cards carry no message; do not read them as signals.".to_string()
    } else if st.udca {
        "  \u{2022} Both pairs (upside-down count and attitude): a high spot card shows an even number of cards or dislike of the suit led; a low one shows an odd number or like.".to_string()
    } else {
        "  \u{2022} Both pairs (standard count and attitude): a high spot card shows an odd number of cards or like of the suit led; a low one shows an even number or dislike.".to_string()
    };
    format!(
        "DEFENSIVE SIGNALLING CONVENTIONS (the carding agreements in use; read every defender's spot card through its OWN pair's agreement, and draw your inferences about the defenders' unseen cards from them):\n{body}"
    )
}

fn hands_opt(original: &[Vec<Card>; 4]) -> [Option<Hand>; 4] {
    [0, 1, 2, 3].map(|s: usize| Some(Hand { cards: original[s].clone() }))
}

#[derive(Clone, Debug)]
pub struct HintInput {
    pub board: BoardState,
    pub original: [Vec<Card>; 4],
    pub bidding: bool,
    pub dummy_exposed: bool,
    pub public: bool,
}

impl HintInput {
    pub fn from_game(g: &Game) -> HintInput {
        HintInput { board: g.snapshot(), original: g.original.clone(), bidding: g.phase == Phase::Bidding, dummy_exposed: g.dummy_exposed(), public: false }
    }

    pub fn at_table(mut self, seat: Seat, net: bool) -> HintInput {
        if net {
            self.board = crate::table_aids::own_view(&self.board, seat);
            self.original = crate::table_aids::own_original(&self.original, &self.board, seat);
            self.public = true;
        }
        self
    }

    pub fn deal_id(&self) -> String {
        if self.public { String::new() } else { pavlicek::deal_id(&self.original) }
    }
}

#[derive(Clone, Debug)]
pub struct FinishedBoard {
    pub board: BoardState,
    pub original: [Vec<Card>; 4],
    pub contract: Option<Contract>,
    pub declarer_tricks: i64,
    pub ns_score: i64,
}

impl FinishedBoard {
    pub fn from_game(g: &Game) -> FinishedBoard {
        FinishedBoard {
            board: g.snapshot(),
            original: g.original.clone(),
            contract: g.contract,
            declarer_tricks: g.outcome.as_ref().map(|o| o.declarer_tricks).unwrap_or(g.board.declarer_tricks),
            ns_score: g.outcome.as_ref().map(|o| o.ns_score).unwrap_or(0),
        }
    }
}

pub fn hint_job(env: Env, settings: Settings, g: HintInput, seat: Seat) -> Job {
    let phase = if g.bidding { "bidding" } else { "play" };
    let title = format!("AI hint \u{2014} {}", if phase == "bidding" { "bidding" } else { "card play" });
    let wait_label = format!("{MODEL_MARK} is thinking about your {}...", if phase == "bidding" { "bid" } else { "card" });
    Job {
        title,
        wait_label,
        build: Box::new(move || {
            let board = g.board.clone();
            let (legal, biq, biq_reason, meanings): (Vec<String>, String, String, Vec<String>) = if phase == "bidding" {
                let legal: Vec<String> = ai::legal_calls(&board.auction, board.dealer).iter().map(bid_to_str).collect();
                let meanings = ai::public_call_meanings(&board.auction, board.dealer);
                let (ns, ew) = settings.side_names();
                let name = if seat_is_ns(seat) { ns } else { ew };
                let (b, why) = ai::system_call(&env.data_dir, &env.sys_dir, &name, seat, board.hands[seat as usize].as_ref(), board.dealer, board.vul(), &board.auction);
                let (c, r) = match b {
                    Some(b) => (bid_to_str(&b), why),
                    None => (String::new(), String::new()),
                };
                (legal, c, r, meanings)
            } else {
                let hand: Vec<Card> = board.hands[seat as usize].as_ref().map(|h| h.cards.clone()).unwrap_or_default();
                let trick: Vec<Card> = board.current_trick.as_ref().map(|t| t.cards.clone()).unwrap_or_default();
                let legal: Vec<String> = ai::legal_cards(&hand, &trick).iter().map(|c| c.to_str()).collect();
                let (c, r) = match card_hint(&env, &settings, &board, seat) {
                    Some((c, why)) => (c.to_str(), why),
                    None => (String::new(), String::new()),
                };
                (legal, c, r, vec![])
            };
            let state_text = ai::bdl_snapshot(
                &board,
                Some(&g.original),
                &ai::SnapOpts {
                    viewer: Some(seat),
                    phase: Some(phase.into()),
                    dummy_visible: phase == "play" && g.dummy_exposed,
                    deal_id: g.deal_id(),
                    current_seat: Some(seat),
                    include_footer: false,
                    ..Default::default()
                },
            );
            let question = format!("{}\n{BRIEF_HINT}", ai::hint_question(phase, seat, &legal, &biq, &biq_reason, &meanings));
            let (ns_name, ew_name) = settings.side_names();
            let (ns, ew) = (get_system(&env.sys_dir, &ns_name), get_system(&env.sys_dir, &ew_name));
            let prompt = ai::hint_prompt(phase, seat, &state_text, &question, Some(&ns), Some(&ew), &signalling_text(&settings));
            let schema = ai::hint_schema(phase, &legal);
            let (biq3, biq4) = (biq.clone(), biq.clone());
            let preamble = if phase == "bidding" && !biq.is_empty() { format!("The computer suggests: bid {}\n\n", bid_symbol_of(&biq)) } else { String::new() };
            let none = legal.is_empty();
            Prepared {
                prompt,
                schema,
                system: ai::SYSTEM_PROMPT.into(),
                check: Box::new(move |a| if none { vec!["there is nothing to choose between".into()] } else { ai::hint_check(a, &biq3) }),
                render: Box::new(move |a| format!("{preamble}{}", render_hint_brief(a, phase, &biq4))),
                fallback: None,
                books: None,
            }
        }),
    }
}

fn bid_symbol_of(s: &str) -> String {
    match biq_core::bidder::reason_text::bid_from_str(s) {
        Ok(b) => ai::bid_symbol(&b),
        Err(_) => s.to_string(),
    }
}

#[derive(Clone, Debug)]
pub struct Closed {
    pub auction: Vec<Bid>,
    pub original: [Vec<Card>; 4],
    pub tricks: Vec<Trick>,
    pub contract: Contract,
    pub declarer_tricks: i64,
    pub ns_score: i64,
    pub ns_system: String,
    pub ew_system: String,
    pub lost: Option<Vec<Lost>>,
}

impl Closed {
    pub fn from_run(r: &crate::rooms::BoardRun) -> Option<Closed> {
        let contract = r.contract?;
        Some(Closed {
            auction: r.auction.clone(),
            original: r.hands.clone(),
            tricks: r.tricks.clone(),
            contract,
            declarer_tricks: r.declarer_tricks,
            ns_score: r.ns_score,
            ns_system: r.ns_system.clone(),
            ew_system: r.ew_system.clone(),
            lost: None,
        })
    }
}

fn tricks_text(c: &Contract, made: i64) -> String {
    let d = made - c.target_tricks() as i64;
    let r = if d > 0 { format!("+{d}") } else if d == 0 { "=".to_string() } else { d.to_string() };
    format!("{made} tricks ({r})")
}

fn dd_lines(label: &str, hands: &[Option<Hand>; 4], tricks: &[Trick], c: &Contract, lost: &[Lost]) -> Vec<String> {
    let trump = if c.suit == NOTRUMP { None } else { Some(c.suit) };
    let mut out = Vec::new();
    for d in lost {
        out.push(ai::dd_fact_line(
            label,
            d.trick as i64,
            seat_to_char(d.seat),
            &d.card.to_str(),
            d.lost as i64,
            &d.best.iter().map(|c| c.to_str()).collect::<Vec<_>>().join(", "),
            Some(seat_to_char(c.declarer)),
        ));
        if d.trick > 1 {
            let left = dd_cards::hands_text(hands, tricks, d.step);
            if !left.is_empty() {
                out.push(format!("      cards left then: {left}"));
            }
        }
        if let Some(b) = d.best.first() {
            let line = dd_cards::line_text(&dd_cards::dd_line(hands, tricks, d.step, trump, *b, 2));
            if !line.is_empty() {
                out.push(format!("      double-dummy line after {}: {line}", b.to_str()));
            }
        }
    }
    out
}

const DD_LINE_NOTE: &str = "Each 'double-dummy line' plays on from the best card with the solver's best cards for all four seats: read the reason from it and from the cards left (who wins each trick, who is then on lead and what they must lead: an endplay, an entry, a ruff, a hold-up) instead of guessing.";

pub fn analysis_job(env: Env, settings: Settings, g: FinishedBoard, lost: Option<Vec<Lost>>, closed: Option<Closed>) -> Job {
    Job {
        title: "AI Analysis".into(),
        wait_label: format!("{MODEL_MARK} is analyzing the hand..."),
        build: Box::new(move || {
            let board = g.board.clone();
            let contract = g.contract;
            let original_hands = hands_opt(&g.original);
            let (ns_sys, ew_sys) = settings.side_names();
            let has_closed = closed.is_some();
            let mut hand_text = String::new();
            let tricks_made = g.declarer_tricks;
            let ns_score = g.ns_score;
            let decl_score = match contract {
                Some(c) if !seat_is_ns(c.declarer) => -ns_score,
                _ => ns_score,
            };
            if let Some(c) = &contract {
                let mut summary = format!("Result: {}, declarer-side score {:+}.", tricks_text(c, tricks_made), decl_score);
                let full: Vec<&Trick> = board.tricks.iter().filter(|t| t.cards.len() == 4).collect();
                if !full.is_empty() && full.len() < 13 {
                    let won = full.iter().filter(|t| t.winner.map(|w| seat_is_ns(w) == seat_is_ns(c.declarer)).unwrap_or(false)).count() as i64;
                    summary += &format!(
                        " The play record stops after trick {} because the hand was CLAIMED: declarer had {} tricks and took {} of the last {}. The result above is the real result.",
                        full.len(),
                        won,
                        tricks_made - won,
                        13 - full.len()
                    );
                }
                hand_text = ai::bdl_snapshot(
                    &board,
                    Some(&g.original),
                    &ai::SnapOpts {
                        viewer: None,
                        phase: Some("finished".into()),
                        dummy_visible: true,
                        contract: Some(*c),
                        result_summary: Some(summary),
                        deal_id: pavlicek::deal_id(&g.original),
                        include_footer: true,
                        ..Default::default()
                    },
                ) + "\n";
            }
            let mut verdict = String::new();
            let mut imps: Option<i64> = None;
            let mut comparison_note = String::new();
            let mut closed_summary = String::new();
            if let Some(cl) = &closed {
                let ns_open = ns_score;
                verdict = ai::room_verdict(ns_open, cl.ns_score).to_string();
                let imp = biq_core::scoring::diff_to_imps(ns_open - cl.ns_score);
                imps = Some(imp as i64);
                closed_summary = format!(
                    "\nClosed room: {} by {}, {} NS {:+}\nIMP swing of open vs closed (NS perspective): {:+}\n",
                    cl.contract.to_str(),
                    seat_to_char(cl.contract.declarer),
                    tricks_text(&cl.contract, cl.declarer_tricks),
                    cl.ns_score,
                    imp
                );
                comparison_note = " Compare the open-room result (the human player's table) with the closed-room result (the same deal at the other table).".into();
            }
            hand_text += &closed_summary;
            let open_lost: Option<Vec<Lost>> = lost.clone().or_else(|| {
                let c = contract?;
                let trump = if c.suit == NOTRUMP { None } else { Some(c.suit) };
                std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| dd_cards::tricks_lost(&original_hands, &board.tricks, trump))).ok()
            });
            let closed_lost: Option<Vec<Lost>> = closed.as_ref().and_then(|cl| {
                cl.lost.clone().or_else(|| {
                    let ch = [0, 1, 2, 3].map(|s: usize| Some(Hand { cards: cl.original[s].clone() }));
                    let trump = if cl.contract.suit == NOTRUMP { None } else { Some(cl.contract.suit) };
                    std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| dd_cards::tricks_lost(&ch, &cl.tricks, trump))).ok()
                })
            });
            let mut dd: Vec<String> = Vec::new();
            if let (Some(l), Some(c)) = (&open_lost, &contract) {
                dd.extend(dd_lines("Open room", &original_hands, &board.tricks, c, l));
            }
            if let Some(cl) = &closed {
                if let Some(l) = &closed_lost {
                    let ch = [0, 1, 2, 3].map(|s: usize| Some(Hand { cards: cl.original[s].clone() }));
                    dd.extend(dd_lines("Closed room", &ch, &cl.tricks, &cl.contract, l));
                }
            }
            if !dd.is_empty() {
                hand_text += &format!(
                    "\nDouble-dummy solver facts (exact; every card not listed was double-dummy optimal; do not contradict them, explain them; a finesse works only when the finessing card plays after the defender holding the honour). {DD_LINE_NOTE}\n{}\n",
                    dd.join("\n")
                );
            }
            let mut facts_text = String::new();
            let lines = ai::auction_facts(&env.data_dir, &env.sys_dir, &original_hands, board.dealer, board.vul(), &board.auction, &ns_sys, &ew_sys);
            let open_lines = lines.clone();
            if !lines.is_empty() {
                facts_text += &format!(
                    "AUCTION FACTS \u{2014} OPEN ROOM (call numbers count from the dealer; 'the system's own call' is the rule-book call for that hand at that point):\n{}\n\n",
                    lines.join("\n")
                );
            }
            if let Some(cl) = &closed {
                let ch = [0, 1, 2, 3].map(|s: usize| Some(Hand { cards: cl.original[s].clone() }));
                let lines = ai::auction_facts(&env.data_dir, &env.sys_dir, &ch, board.dealer, board.vul(), &cl.auction, &cl.ns_system, &cl.ew_system);
                if !lines.is_empty() {
                    facts_text += &format!("AUCTION FACTS \u{2014} CLOSED ROOM:\n{}\n\n", lines.join("\n"));
                }
            }
            let mut systems_text = format!("Open room systems \u{2014} N/S: {ns_sys}, E/W: {ew_sys}.");
            if let Some(cl) = &closed {
                systems_text += &format!(" Closed room systems \u{2014} N/S: {}, E/W: {}.", cl.ns_system, cl.ew_system);
            }
            let mut signals_text = format!("{}\n", signalling_text(&settings));
            if has_closed {
                signals_text += "  (In the closed room the computer signals by the same agreements.)\n";
            }
            let open_decl = contract.map(|c| seat_to_char(c.declarer));
            let closed_decl = closed.as_ref().map(|c| seat_to_char(c.contract.declarer));
            let roles = ai::roles_text(&[("Open room", open_decl), ("Closed room", closed_decl)]);
            let mut declarers: Vec<(String, char)> = Vec::new();
            if let Some(d) = open_decl {
                declarers.push(("open".into(), d));
            }
            if let Some(d) = closed_decl {
                declarers.push(("closed".into(), d));
            }
            let base = ai::hand_analysis_prompt(&systems_text, &signals_text, "S (You)", &comparison_note, "", "", &facts_text, &hand_text, has_closed, &verdict, &roles);
            let at = crate::ai_books::insertion_point(&base, &ai::analysis_question("hand", has_closed, &verdict));
            let prompt = format!("{base}\n{BRIEF_ANALYSIS}");
            let books = crate::ai_books::board_facts(contract.as_ref(), &board.auction, board.dealer, tricks_made, open_lost.as_deref(), &open_lines, imps).map(|f| crate::ai_books::Plan {
                situation: crate::ai_books::situation(&f),
                at,
            });
            let n_calls = std::iter::once(board.auction.len()).chain(closed.iter().map(|c| c.auction.len())).max().unwrap_or(0) as i64;
            let mut rooms: Vec<(&str, Option<&[Lost]>)> = vec![("open", open_lost.as_deref())];
            if closed.is_some() {
                rooms.push(("closed", closed_lost.as_deref()));
            }
            let lost_idx = ai::lost_index(&rooms);
            let lost_idx = if lost_idx.is_empty() { None } else { Some(lost_idx) };
            let verdict2 = verdict.clone();
            let lost_render = lost_idx.clone();
            Prepared {
                prompt,
                schema: ai::analysis_schema("hand", has_closed),
                system: ai::SYSTEM_PROMPT.into(),
                check: Box::new(move |a| ai::analysis_check("hand", n_calls, 13, &verdict2, lost_idx.as_ref(), &declarers, a)),
                render: Box::new(move |a| render_analysis_brief(a, lost_render.as_ref())),
                fallback: None,
                books,
            }
        }),
    }
}

pub const BRIEF_ANALYSIS: &str = "Keep it short and to the point, in the words bridge players use (a fit, HCP, an overcall, a cue bid, \
a finesse, a ruff, an entry, a hold-up, a discard, a signal): at most three key points, the ones that decided the result; each 'why' \
is ONE short sentence (at most 20 words); the takeaway is ONE short sentence (at most 20 words).";

pub const BRIEF_HINT: &str = "Keep the reason to ONE short sentence (at most 25 words), in the words bridge players use.";

pub const BRIEF_POINTS: usize = 3;

fn field(v: &Value, k: &str) -> String {
    match v.get(k) {
        None | Some(Value::Null) => String::new(),
        Some(Value::String(t)) => t.trim().to_string(),
        Some(x) => x.to_string(),
    }
}

pub fn render_analysis_brief(ans: &Value, lost: Option<&ai::LostIndex>) -> String {
    use iq_llm::brief::{clip, ONE_SENTENCE, SENTENCE_CHARS};
    let mut out: Vec<String> = vec![];
    let verdict = field(ans, "verdict");
    if !verdict.is_empty() && verdict != "false" {
        out.push(format!("Verdict: {verdict}"));
    }
    let points = ans.get("key_points").and_then(Value::as_array).cloned().unwrap_or_default();
    for (i, p) in points.iter().take(BRIEF_POINTS).enumerate() {
        out.push(format!("{}. {}, {} ({} room)", i + 1, field(p, "who"), field(p, "when"), field(p, "room")));
        let cost = match ai::solver_cost(p, lost) {
            Some(n) => format!("{n} trick{} (double-dummy solver)", if n == 1 { "" } else { "s" }),
            None => field(p, "cost"),
        };
        let mut parts = vec![format!("Played: {}", field(p, "action")), format!("Better: {}", field(p, "better"))];
        if !cost.is_empty() {
            parts.push(format!("Cost: {cost}"));
        }
        out.push(format!("   {}", parts.join(SEP)));
        let why = clip(&field(p, "why"), ONE_SENTENCE, SENTENCE_CHARS);
        if !why.is_empty() {
            out.push(format!("   Why: {why}"));
        }
    }
    let t = clip(&field(ans, "takeaway"), ONE_SENTENCE, SENTENCE_CHARS);
    if !t.is_empty() {
        out.push(format!("Takeaway: {t}"));
    }
    out.join("\n")
}

pub const SEP: &str = " \u{b7} ";

pub fn render_hint_brief(ans: &Value, phase: &str, biq_choice: &str) -> String {
    let mut a = ans.clone();
    if let Some(r) = ans.get("reason").and_then(Value::as_str) {
        let c = iq_llm::brief::clip(r, iq_llm::brief::TWO_SENTENCES, 240);
        if !c.is_empty() {
            a["reason"] = Value::String(c);
        }
    }
    ai::render_hint(&a, phase, biq_choice)
}

#[cfg(test)]
mod brief_tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn the_short_analysis_is_short_and_reads_back() {
        let point = |n: u32| json!({"room": "open", "who": "S", "when": format!("trick {n}"), "action": "South played the SK", "better": "the SA",
            "cost": "1 trick", "why": "Cash the ace first to keep the entry to dummy. Then the hearts run. More words here."});
        let a = json!({"verdict": "open room better", "key_points": [point(2), point(3), point(4), point(5)],
            "takeaway": "Count your entries before you finesse. Always. Every time."});
        let t = render_analysis_brief(&a, None);
        assert!(t.starts_with("Verdict: open room better\n1. S, trick 2 (open room)\n   Played: South played the SK \u{b7} Better: the SA \u{b7} Cost: 1 trick\n   Why: Cash the ace first to keep the entry to dummy.\n"), "{t}");
        assert!(t.contains("3. S, trick 4") && !t.contains("trick 5") && !t.contains("hearts run"), "{t}");
        assert!(t.ends_with("Takeaway: Count your entries before you finesse."), "{t}");
        assert_eq!(t.lines().count(), 1 + 3 * 3 + 1, "{t}");
        let p = crate::annotate::parse_ai(&t);
        assert_eq!(p.points.len(), 3);
        assert_eq!((p.points[0].played.as_str(), p.points[0].better.as_str(), p.points[0].cost.as_str()), ("South played the SK", "the SA", "1 trick"));
        assert_eq!(p.points[0].why, "Cash the ace first to keep the entry to dummy.");
        assert_eq!((p.verdict.as_str(), p.takeaway.as_str()), ("open room better", "Count your entries before you finesse."));
        assert!(BRIEF_ANALYSIS.contains("finesse") && BRIEF_HINT.contains("ONE short sentence"));
        let h = render_hint_brief(&json!({"card": "SK", "technique": "finesse", "reason": "Lead toward the king. West holds the ace. And more. And more."}), "play", "");
        assert!(h.ends_with("Lead toward the king. West holds the ace."), "{h}");
    }
}
