// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use biq_core::models::*;
use biq_core::play::dd_cards::Lost;
use iq_books::cache::{self, Cache};
use iq_books::{Background, Book, Situation};
use iq_llm::Config;
use serde_json::Value;

pub const BOOK_TOPIC: &str = "bridge";
pub const CACHE_GAME: &str = "bridge";
pub const PROMPT_VERSION: &str = "biq-books-1";
pub const REFERENCE_CAP_TOKENS: usize = 3000;

pub const QUESTION_BOOKS: &str = "Use the BACKGROUND only to explain why things happened on this board; never quote a book and never give a page or chapter number.";
pub const QUESTION_CULTURE: &str = "If an entry of the CULTURE section truly fits this board, the takeaway may tie it to the facts in a few words, following its rules of use; name a person or a book only from that entry. Otherwise make no cultural reference.";

#[derive(Clone, Debug, Default, PartialEq)]
pub struct BoardFacts {
    pub level: u8,
    pub strain: Suit,
    pub doubled: bool,
    pub human_declares: bool,
    pub result: i64,
    pub declarer_lost: i64,
    pub defence_lost: i64,
    pub lead_lost: i64,
    pub off_system_calls: usize,
    pub competitive: bool,
    pub has_closed: bool,
    pub imps: i64,
}

impl BoardFacts {
    pub fn slam(&self) -> bool {
        self.level >= 6
    }
    pub fn game(&self) -> bool {
        let need = match self.strain {
            NOTRUMP => 3,
            SPADES | HEARTS => 4,
            _ => 5,
        };
        self.level >= need
    }
    pub fn notrump(&self) -> bool {
        self.strain == NOTRUMP
    }
}

pub fn board_facts(contract: Option<&Contract>, auction: &[Bid], dealer: Seat, tricks_made: i64, lost: Option<&[Lost]>, auction_lines: &[String], imps: Option<i64>) -> Option<BoardFacts> {
    let c = contract?;
    let declaring = |s: Seat| seat_is_ns(s) == seat_is_ns(c.declarer);
    let leader = (c.declarer + 1) % 4;
    let (mut decl, mut def, mut lead) = (0, 0, 0);
    for l in lost.unwrap_or(&[]) {
        if declaring(l.seat) {
            decl += l.lost as i64;
        } else {
            def += l.lost as i64;
            if l.trick == 1 && l.seat == leader {
                lead += l.lost as i64;
            }
        }
    }
    let bid_by = |ns: bool| auction.iter().enumerate().any(|(i, b)| !b.is_pass && !b.is_double && !b.is_redouble && seat_is_ns(((dealer as usize + i) % 4) as Seat) == ns);
    let off = auction_lines.iter().filter(|l| l.contains("system's own call here:") && !l.contains("system's own call here: the same]")).count();
    Some(BoardFacts {
        level: c.level,
        strain: c.suit,
        doubled: c.doubled || c.redoubled,
        human_declares: seat_is_ns(c.declarer),
        result: tricks_made - c.target_tricks() as i64,
        declarer_lost: decl,
        defence_lost: def,
        lead_lost: lead,
        off_system_calls: off,
        competitive: bid_by(true) && bid_by(false),
        has_closed: imps.is_some(),
        imps: imps.unwrap_or(0),
    })
}

pub fn situation(f: &BoardFacts) -> Situation {
    let mut s = Situation::default();
    let suit = !f.notrump();
    let down = f.result < 0;
    if f.lead_lost > 0 {
        s = s.reference("D1. The lead").reference(if suit { "D3. Suit contracts" } else { "D2. No-trump contracts" }).reference("D4. Inferences from the auction");
        s = s.tag("inference").tag("reading opponents").tag("defence");
    }
    if f.slam() {
        s = s.reference("L1. What a slam needs").tag("slam");
        if down {
            s = s.reference("L3. Cue-bids").reference("L2. Asking for aces");
        }
        if !f.human_declares {
            s = s.tag("slam defence");
        }
    }
    let wrong_contract = down && f.declarer_lost == 0;
    if wrong_contract || f.off_system_calls > 0 {
        s = s.reference("B6. Common sequence errors").reference("H1. Bidding errors").tag("bidding").tag("evaluation");
        if f.off_system_calls > 0 {
            s = s.tag("system");
        }
        if !f.slam() {
            if f.game() && f.notrump() {
                s = s.reference("B2. Choosing between no-trump game").reference("B3. Stoppers").tag("notrump").tag("fit");
            }
            s = s.reference("B4. Level").tag("game versus partscore");
        }
    }
    if f.competitive {
        s = s.reference("B5. Competitive auctions").tag("competitive").tag("total tricks");
    }
    if f.doubled && down {
        s = s.reference("G2. Typical swings").tag("discipline");
    }
    if f.declarer_lost > 0 {
        s = s.reference("E1. The plan").reference("E2. Sources of tricks");
        s = if suit { s.reference("E5. Trump management").reference("M2. Timing of the trumps") } else { s.reference("E3. Hold-up and communication") };
        s = s.reference("E4. Entries").reference("H2. Play errors").reference("M4. Safety plays");
        s = s.tag("declarer play").tag("card play").tag("technique");
    }
    if f.defence_lost > f.lead_lost {
        s = s.reference("N1. Plan for the defence").reference("F2. Strategy").reference("F3. Signals").reference("F4. Returns").reference("H3. Defence errors");
        s = s.tag("defence").tag("counting");
    }
    if f.declarer_lost == 0 && f.defence_lost == 0 && !down {
        s = s.tag("fundamentals").tag("accuracy");
    }
    if f.has_closed {
        s = s.reference("G2. Typical swings").reference("G1. IMP table").tag("teams");
        if f.imps.abs() >= 10 {
            s = s.tag("nerve");
        }
    }
    s.reference("H4. Luck versus skill").reference("J. Questions an analyst")
}

pub fn insertion_point(prompt: &str, question: &str) -> usize {
    if !question.is_empty() && prompt.ends_with(question) { prompt.len() - question.len() } else { 0 }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Applied {
    pub prompt: String,
    pub key: String,
    pub books: Option<Background>,
}

pub fn cache_key(prompt: &str, system: &str, schema: &Value, book: &Book, cfg: &Config) -> String {
    cache::hash_parts(&[system, prompt, &schema.to_string(), &book.hash(), PROMPT_VERSION, &cache::model_id(cfg)])
}

pub fn apply(prompt: &str, at: usize, system: &str, schema: &Value, sit: &Situation, book: Option<&Book>, recent: &[String], cfg: &Config) -> Applied {
    let Some(book) = book else {
        return Applied { prompt: prompt.to_string(), key: String::new(), books: None };
    };
    let key = cache_key(prompt, system, schema, book, cfg);
    let cap = iq_books::chars_for_tokens(REFERENCE_CAP_TOKENS);
    let bg = iq_books::compose("bridge", book, sit, recent, cap, iq_books::max_background_chars(cfg));
    let at = if prompt.is_char_boundary(at) { at.min(prompt.len()) } else { 0 };
    let mut out = String::with_capacity(prompt.len() + bg.text.len() + 400);
    out.push_str(&prompt[..at]);
    out.push_str(&bg.text);
    out.push_str("\n\n");
    out.push_str(&prompt[at..]);
    out.push('\n');
    out.push_str(QUESTION_BOOKS);
    if !bg.culture_used.is_empty() {
        out.push('\n');
        out.push_str(QUESTION_CULTURE);
    }
    Applied { prompt: out, key, books: Some(bg) }
}

pub struct Run {
    pub applied: Applied,
    pub cache: Option<Cache>,
}

impl Run {
    pub fn start(prompt: &str, at: usize, system: &str, schema: &Value, sit: &Situation, cfg: &Config) -> Run {
        let book = Book::for_topic(BOOK_TOPIC);
        let applied = apply(prompt, at, system, schema, sit, book.as_ref(), &iq_books::culture::recent(BOOK_TOPIC), cfg);
        let cache = if applied.key.is_empty() { None } else { Cache::for_game(CACHE_GAME) };
        Run { applied, cache }
    }

    pub fn cached(&self) -> Option<Value> {
        self.cache.as_ref()?.load(&self.applied.key)
    }

    pub fn asked(&self) {
        if let Some(b) = &self.applied.books {
            iq_books::culture::record(BOOK_TOPIC, &b.culture_used);
        }
    }

    pub fn store(&self, answer: &Value) {
        if let Some(c) = &self.cache {
            let _ = c.store(&self.applied.key, answer);
        }
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Plan {
    pub situation: Situation,
    pub at: usize,
}
