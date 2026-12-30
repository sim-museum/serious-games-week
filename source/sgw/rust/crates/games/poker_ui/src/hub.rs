// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use poker::rng::PyRandom;
use poker::savegame::{buy_prompt, BUY_WAIT};
use poker::logic::{DecisionJournal, SessionStats};
use poker::trainers::*;

pub fn html_plain(html: &str) -> String {
    let mut out = String::new();
    let mut tag = String::new();
    let mut in_tag = false;
    for c in html.chars() {
        if in_tag {
            if c == '>' {
                let t = tag.trim().to_lowercase();
                let name: String = t.trim_start_matches('/').chars().take_while(|c| c.is_alphanumeric()).collect();
                match (name.as_str(), t.starts_with('/')) {
                    ("br", _) => out.push('\n'),
                    ("tr", true) => out.push('\n'),
                    ("td", true) => out.push_str("   "),
                    ("th", true) => out.push_str("   "),
                    _ => {}
                }
                in_tag = false;
                tag.clear();
            } else {
                tag.push(c);
            }
        } else if c == '<' {
            in_tag = true;
        } else {
            out.push(c);
        }
    }
    crate::aids::decode_entities(&out)
}

pub enum Kind {
    Akq(Akq),
    Jam(JamOrFold),
    Indiff { bet: i64, bluff: i64 },
    Mtt(MttDrill),
    Variance { bankroll: i64 },
    Plain,
    Doc { doc: Doc, mono: bool },
    Mindset { emo: i64, note: String },
    Buy { amount: i64, prompt: String, wait: bool, rebuy: bool },
    File { save: bool, path: String },
    Chat { input: String },
}

pub struct Hub {
    pub kind: Kind,
    pub title: String,
    pub text: String,
    pub note: String,
    pub waiting: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Block {
    pub kind: i32,
    pub cells: Vec<String>,
}

pub type Doc = (Vec<Block>, Vec<(f32, bool)>);

fn blk(kind: i32, cells: &[&str]) -> Block {
    Block { kind, cells: cells.iter().map(|c| c.to_string()).collect() }
}

pub fn doc_hand_class(stats: &[(String, ClassStat)], bb_amount: f64) -> Doc {
    let mut blocks = vec![Block { kind: 6, cells: HAND_CLASS_HEAD.iter().map(|c| c.to_string()).collect() }];
    blocks.extend(hand_class_rows(stats, bb_amount).into_iter().map(|r| Block { kind: 7, cells: r.to_vec() }));
    (blocks, vec![(0.14, false), (0.14, true), (0.14, true), (0.14, true), (0.22, true), (0.22, true)])
}

pub fn doc_calibration(journal: &DecisionJournal) -> Doc {
    let blocks = match calibration_facts(journal) {
        None => vec![blk(5, &[CALIBRATION_EMPTY])],
        Some((n, brier, cal)) => vec![
            blk(8, &["Predictions", &n]),
            blk(8, &["Calibration score", &brier]),
            blk(8, &["Calibration", &format!("{cal}%  (higher is better; 0% = chance)")]),
            blk(5, &[CALIBRATION_NOTE]),
        ],
    };
    (blocks, vec![])
}

pub fn doc_range(history: &[String]) -> Doc {
    let mut blocks = vec![blk(0, &["Range-narrowing walkthrough — refine villain's range"]), blk(5, &[RANGE_INTRO])];
    let rows = range_narrowing_rows(history);
    if rows.is_empty() {
        blocks.push(blk(2, &["", "(no actions in this hand to narrow)"]));
    } else {
        blocks.push(blk(6, &["#", "Action", "Range after", "Effect"]));
        for (i, (act, pct, effect)) in rows.iter().enumerate() {
            blocks.push(blk(7, &[&(i + 1).to_string(), act, &format!("~{pct}%"), effect]));
        }
    }
    (blocks, vec![(0.07, true), (0.43, false), (0.2, true), (0.3, false)])
}

pub fn doc_tilt(stats: &SessionStats) -> Doc {
    let (score, msg, times) = tilt_parts(stats);
    let blocks = vec![
        blk(8, &["Tilt score", &format!("{score}/100")]),
        blk(2, &["", &msg]),
        blk(1, &["Decision-time series, last 12"]),
        blk(2, &["", &if times.is_empty() { "(no decisions yet)".to_string() } else { times.join("   ") }]),
    ];
    (blocks, vec![])
}

pub fn doc_help(keys: &[crate::keys::KeyRow]) -> Doc {
    use poker::helptext::HelpBlock;
    let mut blocks = vec![];
    for b in poker::helptext::help_blocks() {
        blocks.push(match b {
            HelpBlock::Title(t) => blk(0, &[&t]),
            HelpBlock::Heading(t) => blk(1, &[&t]),
            HelpBlock::Para { lead, text } => blk(2, &[&lead, &text]),
            HelpBlock::Row(k, d) => blk(3, &[&k, &d]),
            HelpBlock::Bullet(t) => blk(4, &[&t]),
        });
    }
    blocks.push(blk(1, &["All commands and their keys"]));
    let mut place = "";
    for r in keys {
        if r.place != place {
            place = r.place;
            blocks.push(blk(2, &[place, ""]));
        }
        blocks.push(blk(3, &[&r.keys, &r.command]));
    }
    (blocks, vec![(0.22, false), (0.78, false)])
}

#[derive(Clone, Debug, Default)]
pub struct HubView {
    pub title: String,
    pub intro: String,
    pub state: String,
    pub score: String,
    pub body: String,
    pub btns: Vec<(String, bool)>,
    pub sliders: Vec<(String, i64, i64, i64, String)>,
    pub spin: Option<(String, i64, i64, i64, String)>,
    pub note_box: Option<(String, String, String)>,
    pub path: Option<String>,
    pub path_label: String,
    pub result: String,
    pub mono: bool,
    pub about: bool,
    pub doc: Option<Doc>,
}

pub const AKQ_INTRO: &str = "Three-card deck: A, K, Q.  You and the bot each draw one.  Pot starts at 2.  Bettor may bet 1 or check; if checked, showdown — high card wins.  If bet, caller may call (showdown) or fold (bettor wins pot).\n\nGame-theory solution: Bettor value-bets A always, checks K always, bluffs Q with probability 1/3.  Caller calls with K with probability 1/2 (always folds Q, always calls A).";
pub const INDIFF_INTRO: &str = "Pot = $100.  Villain bets $X (slider).  Hero has a bluff-catcher.  Adjust villain's bluff% (slider) — find the bluff frequency that makes EV(call) = EV(fold).  This equals Pot / (Pot + Bet).";
pub const MTT_INTRO: &str = "Scenario: 4 players left, 3 cash, prize pool $1000 (payouts $500/$300/$200).  You're 3rd in chips, a big stack shoves on you.  Your call is +ChipEV but possibly -$EV because of ICM.  Choose your action.";
pub const JAM_INTRO: &str = "You are in the small blind, heads-up, with this effective stack.  Push or fold?";
pub const RANGE_INTRO: &str = "Below is each meaningful action this hand.  After each, the prior range narrows by removing hands inconsistent with the action (P(hand|action) ∝ P(action|hand) · P(hand)).";

impl Hub {
    pub fn plain(title: &str, text: &str) -> Hub {
        Hub { kind: Kind::Plain, title: title.into(), text: text.into(), note: String::new(), waiting: false }
    }
    pub fn doc(title: &str, doc: Doc, mono: bool) -> Hub {
        Hub { kind: Kind::Doc { doc, mono }, title: title.into(), text: String::new(), note: String::new(), waiting: false }
    }
    pub fn akq() -> Hub {
        Hub { kind: Kind::Akq(Akq::new()), title: "AKQ Game".into(), text: String::new(), note: String::new(), waiting: false }
    }
    pub fn jam(rng: &mut PyRandom) -> Hub {
        Hub { kind: Kind::Jam(JamOrFold::new(rng)), title: "Push-or-Fold (Equilibrium)".into(), text: String::new(), note: String::new(), waiting: false }
    }
    pub fn indiff() -> Hub {
        Hub { kind: Kind::Indiff { bet: 75, bluff: 33 }, title: "Bluff-Catcher's EV vs Bluff Frequency".into(), text: String::new(), note: String::new(), waiting: false }
    }
    pub fn mtt(rng: &mut PyRandom) -> Hub {
        Hub { kind: Kind::Mtt(MttDrill::new(rng)), title: "Bubble — ChipEV vs Real-$EV".into(), text: String::new(), note: String::new(), waiting: false }
    }
    pub fn variance(bankroll: i64) -> Hub {
        Hub { kind: Kind::Variance { bankroll }, title: "Statistics & Bankroll".into(), text: String::new(), note: String::new(), waiting: false }
    }
    pub fn mindset(initial_emotion: i64) -> Hub {
        Hub { kind: Kind::Mindset { emo: initial_emotion, note: String::new() }, title: "The Seven Attitudes — session snapshot".into(), text: String::new(), note: String::new(), waiting: false }
    }
    pub fn buy(stack: i64, blind_level: usize, in_progress: bool) -> Hub {
        let (amount, prompt) = buy_prompt(stack, blind_level);
        let text = if in_progress { BUY_WAIT.to_string() } else { String::new() };
        Hub { kind: Kind::Buy { amount, prompt, wait: in_progress, rebuy: false }, title: "Buy More Chips".into(), text, note: String::new(), waiting: false }
    }
    pub fn rebuy(amount: i64, secs: i64) -> Hub {
        let prompt = format!(
            "You are out of chips: buy more chips?\n\nOK buys ${amount} (the table's starting stack); type another amount first if you like. Close this box to sit out.\nWithout an answer within {secs} seconds you sit out the next hand. Chips cannot be bought during a hand."
        );
        Hub { kind: Kind::Buy { amount, prompt, wait: false, rebuy: true }, title: "Out of chips".into(), text: String::new(), note: String::new(), waiting: false }
    }
    pub fn is_rebuy(&self) -> bool {
        matches!(self.kind, Kind::Buy { rebuy: true, .. })
    }
    pub fn chat() -> Hub {
        Hub { kind: Kind::Chat { input: String::new() }, title: "Table chat".into(), text: String::new(), note: String::new(), waiting: false }
    }
    pub fn file(save: bool, path: String) -> Hub {
        Hub { kind: Kind::File { save, path }, title: if save { "Save Game" } else { "Load Game" }.into(), text: String::new(), note: String::new(), waiting: false }
    }

    pub fn button(&mut self, i: usize, rng: &mut PyRandom, instant_next: bool) {
        match &mut self.kind {
            Kind::Akq(g) => match i {
                0 if g.deal_btn => g.deal(rng),
                1 if g.act_a.enabled => g.act("bet", rng),
                2 if g.act_b.enabled => g.act("check", rng),
                _ => {}
            },
            Kind::Jam(j) => {
                if i < 2 {
                    j.answer(if i == 0 { "push" } else { "fold" });
                    if instant_next {
                        j.next(rng);
                    } else {
                        self.waiting = true;
                    }
                }
            }
            Kind::Mtt(m) => {
                if i < 2 {
                    m.answer(if i == 0 { "call" } else { "fold" });
                    if instant_next {
                        m.next(rng);
                    } else {
                        self.waiting = true;
                    }
                }
            }
            _ => {}
        }
    }

    pub fn next_scenario(&mut self, rng: &mut PyRandom) {
        self.waiting = false;
        match &mut self.kind {
            Kind::Jam(j) => j.next(rng),
            Kind::Mtt(m) => m.next(rng),
            _ => {}
        }
    }

    pub fn pending_next(&self) -> bool {
        self.waiting
    }

    pub fn delay_ms(&self) -> u64 {
        match self.kind {
            Kind::Jam(_) => 1500,
            Kind::Mtt(_) => 2500,
            _ => 0,
        }
    }

    pub fn slider(&mut self, i: usize, v: i64) {
        if let Kind::Indiff { bet, bluff } = &mut self.kind {
            if i == 0 {
                *bet = v;
            } else {
                *bluff = v;
            }
        }
    }

    pub fn set_spin(&mut self, v: i64) {
        match &mut self.kind {
            Kind::Variance { bankroll } => *bankroll = v,
            Kind::Mindset { emo, .. } => *emo = v,
            Kind::Buy { amount, .. } => *amount = v,
            _ => {}
        }
    }

    pub fn view(&self, body_of: &dyn Fn(&Kind) -> String) -> HubView {
        let mut v = HubView { title: self.title.clone(), result: self.note.clone(), ..HubView::default() };
        match &self.kind {
            Kind::Akq(g) => {
                v.intro = AKQ_INTRO.into();
                v.state = g.state.clone();
                v.score = g.score.clone();
                v.body = g.log.join("\n");
                v.btns = vec![("Deal".into(), g.deal_btn), (g.act_a.text.clone(), g.act_a.enabled), (g.act_b.text.clone(), g.act_b.enabled)];
                v.mono = true;
            }
            Kind::Jam(j) => {
                v.intro = JAM_INTRO.into();
                v.state = j.scenario.clone();
                v.score = j.score.clone();
                v.body = j.feedback.iter().map(|s| html_plain(s)).collect::<Vec<_>>().join("\n");
                v.btns = vec![("PUSH ALL-IN".into(), true), ("FOLD".into(), true)];
            }
            Kind::Indiff { bet, bluff } => {
                let (bl, pl, text) = indifference(*bet, *bluff);
                v.intro = INDIFF_INTRO.into();
                v.body = html_plain(&text);
                v.sliders = vec![("Bet size $".into(), *bet, 10, 300, bl), ("Villain bluff% ".into(), *bluff, 0, 100, pl)];
                v.mono = true;
            }
            Kind::Mtt(m) => {
                v.intro = MTT_INTRO.into();
                v.state = m.scenario.clone();
                v.body = m.feedback.iter().map(|s| html_plain(s)).collect::<Vec<_>>().join("\n");
                v.btns = vec![("CALL".into(), true), ("FOLD".into(), true)];
            }
            Kind::Variance { bankroll } => {
                v.body = body_of(&self.kind);
                v.spin = Some(("Lifetime bankroll $:".into(), *bankroll, 0, 1_000_000, "Save".into()));
                v.mono = true;
            }
            Kind::Plain => {
                v.body = self.text.clone();
                v.about = self.title.starts_with("About ");
                if self.title.starts_with("Range") {
                    v.intro = RANGE_INTRO.into();
                }
                v.mono = self.title == "bb/100 by starting hand" || self.title.starts_with("Range");
            }
            Kind::Doc { doc, mono } => {
                v.doc = Some(doc.clone());
                v.mono = *mono;
            }
            Kind::Mindset { emo, note } => {
                v.body = body_of(&self.kind);
                v.spin = Some(("Emotion (1=tilted, 10=calm):".into(), *emo, 1, 10, "Log now".into()));
                v.note_box = Some(("Journal entry (this hand or session):".into(), note.clone(), "Save entry".into()));
            }
            Kind::Buy { amount, prompt, wait, .. } => {
                if *wait {
                    v.body = self.text.clone();
                } else {
                    v.body = prompt.clone();
                    v.spin = Some(("Add how many chips?".into(), *amount, 1, 1_000_000, "OK".into()));
                }
            }
            Kind::Chat { input } => {
                v.body = body_of(&self.kind);
                v.path = Some(input.clone());
                v.path_label = "Say:".into();
                v.btns = vec![("Send".into(), true)];
            }
            Kind::File { save, path } => {
                v.body = if *save {
                    "Save the whole game (every hand's log, plus stacks, board and blinds to resume from) to a JSON file you can load later.".into()
                } else {
                    "Load a previously-saved game and resume from where it was saved.".into()
                };
                if self.note.is_empty() {
                    v.path = Some(path.clone());
                    v.btns = vec![(if *save { "Save" } else { "Load" }.into(), true)];
                }
            }
        }
        v
    }
}
