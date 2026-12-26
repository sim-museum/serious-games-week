// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use crate::cards::Deck;
use crate::logic::{hand_strength_percentile, nash_push_pct, DecisionJournal, SessionStats};
use crate::pystats::{c_pow, py_sum, pstdev, Num};
use crate::rng::PyRandom;

pub fn fmt_f(x: f64, prec: usize, plus: bool, comma: bool) -> String {
    let neg = x.is_sign_negative() && !x.is_nan();
    let body = format!("{:.*}", prec, x.abs());
    let body = if comma {
        let (int, frac) = match body.split_once('.') {
            Some((i, f)) => (i.to_string(), Some(f.to_string())),
            None => (body.clone(), None),
        };
        let mut out = String::new();
        for (k, ch) in int.chars().enumerate() {
            if k > 0 && (int.len() - k) % 3 == 0 {
                out.push(',');
            }
            out.push(ch);
        }
        match frac {
            Some(f) => format!("{out}.{f}"),
            None => out,
        }
    } else {
        body
    };
    let sign = if neg {
        "-"
    } else if plus {
        "+"
    } else {
        ""
    };
    format!("{sign}{body}")
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Role {
    Bettor,
    Caller,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Btn {
    pub text: String,
    pub enabled: bool,
}

fn btn(t: &str, e: bool) -> Btn {
    Btn { text: t.to_string(), enabled: e }
}

pub struct Akq {
    score_bettor: f64,
    score_caller: f64,
    pub hands_played: i64,
    role: Role,
    hero: char,
    bot: char,
    pub state: String,
    pub score: String,
    pub deal_btn: bool,
    pub act_a: Btn,
    pub act_b: Btn,
    pub act_c: Btn,
    pub log: Vec<String>,
}

fn rank(c: char) -> usize {
    "AKQ".find(c).unwrap()
}

impl Akq {
    pub fn new() -> Akq {
        Akq {
            score_bettor: 0.0,
            score_caller: 0.0,
            hands_played: 0,
            role: Role::Bettor,
            hero: 'A',
            bot: 'K',
            state: "Press 'Deal' to start.".into(),
            score: "Hands: 0  |  Your net: $0.00".into(),
            deal_btn: true,
            act_a: btn("Bet / Bluff", false),
            act_b: btn("Check / Fold", false),
            act_c: btn("Call", false),
            log: vec![],
        }
    }

    pub fn deal(&mut self, rng: &mut PyRandom) {
        let mut deck = ['A', 'K', 'Q'];
        rng.shuffle(&mut deck);
        self.hero = deck[0];
        self.bot = deck[1];
        self.role = if self.hands_played % 2 == 0 { Role::Bettor } else { Role::Caller };
        if self.role == Role::Bettor {
            self.state = format!("You're the BETTOR.  Your card: {}.  Bet (+1 to win pot+1) or Check (showdown)?", self.hero);
            self.act_a = btn("Bet 1", true);
            self.act_b = btn("Check", true);
            self.act_c.enabled = false;
        } else {
            let bot_action = self.bot_bettor_action(rng);
            self.state = format!("You're the CALLER.  Your card: {}.  Bot's action: {}.", self.hero, bot_action.to_uppercase());
            if bot_action == "bet" {
                self.act_a = btn("Call (showdown for 2)", true);
                self.act_b = btn("Fold", true);
                self.act_c.enabled = false;
            } else {
                self.resolve_caller_showdown();
                return;
            }
        }
        self.deal_btn = false;
    }

    fn bot_bettor_action(&self, rng: &mut PyRandom) -> &'static str {
        match self.bot {
            'A' => "bet",
            'Q' => {
                if rng.random() < 1.0 / 3.0 { "bet" } else { "check" }
            }
            _ => "check",
        }
    }

    fn bot_caller_action(&self, rng: &mut PyRandom) -> &'static str {
        match self.bot {
            'A' => "call",
            'K' => {
                if rng.random() < 0.5 { "call" } else { "fold" }
            }
            _ => "fold",
        }
    }

    pub fn act(&mut self, what: &str, rng: &mut PyRandom) {
        let win = rank(self.hero) < rank(self.bot);
        let (h, b) = (self.hero, self.bot);
        if self.role == Role::Bettor {
            if what == "bet" {
                let bot = self.bot_caller_action(rng);
                if bot == "fold" {
                    self.score_bettor += 1.0;
                    self.log.push(format!("You bet {h}, bot ({b}) folds. You win 1."));
                } else if win {
                    self.score_bettor += 2.0;
                    self.log.push(format!("You bet {h}, bot calls with {b}. You win 2."));
                } else {
                    self.score_bettor -= 1.0;
                    self.log.push(format!("You bet {h}, bot calls with {b}. You lose 1."));
                }
            } else if win {
                self.score_bettor += 1.0;
                self.log.push(format!("Check showdown: you {h} vs bot {b}. You win 1."));
            } else {
                self.score_bettor -= 1.0;
                self.log.push(format!("Check showdown: you {h} vs bot {b}. You lose 1."));
            }
        } else if what == "bet" {
            if win {
                self.score_caller += 2.0;
                self.log.push(format!("You call with {h}, bot had {b}. You win 2."));
            } else {
                self.score_caller -= 1.0;
                self.log.push(format!("You call with {h}, bot had {b}. You lose 1."));
            }
        } else {
            self.score_caller -= 1.0;
            self.log.push(format!("You fold to bot's bet with {h}. You lose 1 (forfeit)."));
        }
        self.hands_played += 1;
        self.score = self.score_text();
        self.act_a.enabled = false;
        self.act_b.enabled = false;
        self.act_c.enabled = false;
        self.deal_btn = true;
    }

    fn score_text(&self) -> String {
        format!("Hands: {}  |  Your net: ${}", self.hands_played, fmt_f(self.score_bettor + self.score_caller, 2, true, false))
    }

    fn resolve_caller_showdown(&mut self) {
        let (h, b) = (self.hero, self.bot);
        if rank(h) < rank(b) {
            self.score_caller += 1.0;
            self.log.push(format!("Bot checked. Showdown: you {h} beats {b}. You win 1."));
        } else {
            self.score_caller -= 1.0;
            self.log.push(format!("Bot checked. Showdown: you {h} loses to {b}. You lose 1."));
        }
        self.hands_played += 1;
        self.score = self.score_text();
        self.deal_btn = true;
    }
}

impl Default for Akq {
    fn default() -> Akq {
        Akq::new()
    }
}

#[derive(Clone, Debug)]
pub struct JamScenario {
    pub stack: i64,
    pub hole: [String; 2],
    pub pct: f64,
    pub push_band: f64,
    pub truth: &'static str,
}

pub struct JamOrFold {
    pub correct: i64,
    pub total: i64,
    pub current: Option<JamScenario>,
    pub scenario: String,
    pub score: String,
    pub feedback: Vec<String>,
}

impl JamOrFold {
    pub fn new(rng: &mut PyRandom) -> JamOrFold {
        let mut j = JamOrFold { correct: 0, total: 0, current: None, scenario: String::new(), score: "Score: 0 / 0".into(), feedback: vec![] };
        j.next(rng);
        j
    }

    pub fn next(&mut self, rng: &mut PyRandom) {
        let stack = *rng.choice(&[5i64, 7, 10, 12, 15, 20]);
        let mut deck = Deck::new();
        deck.shuffle(rng);
        let h0 = deck.deal(1)[0];
        let h1 = deck.deal(1)[0];
        let hole = [h0.to_string(), h1.to_string()];
        let pct = hand_strength_percentile(&hole);
        let push_band = nash_push_pct(stack as f64);
        let truth = if pct >= 1.0 - push_band { "push" } else { "fold" };
        self.scenario = format!("Stack: {stack} bb     Hand: {} {}", hole[0], hole[1]);
        self.current = Some(JamScenario { stack, hole, pct, push_band, truth });
    }

    pub fn answer(&mut self, choice: &str) {
        let Some(c) = self.current.clone() else { return };
        self.total += 1;
        let hand = format!("{} {}", c.hole[0], c.hole[1]);
        let prefix = format!("<b>#{}</b> [{}bb {}, you {}]", self.total, c.stack, hand, choice.to_uppercase());
        let band = format!("{:.0}%", c.push_band * 100.0);
        let msg = if choice == c.truth {
            self.correct += 1;
            format!(
                "{prefix}  <span style='color:#8f8'>Correct.</span>  Game-theory push range at {}bb is the top {band} of hands.  Hand strength: {}.",
                c.stack,
                fmt_f(c.pct, 2, false, false)
            )
        } else {
            format!(
                "{prefix}  <span style='color:#f77'>Off.</span>  Game theory says {} at {}bb (top {band}).  Hand strength: {}.",
                c.truth.to_uppercase(),
                c.stack,
                fmt_f(c.pct, 2, false, false)
            )
        };
        self.feedback.push(msg);
        self.score = format!("Score: {} / {}", self.correct, self.total);
    }
}

pub fn indifference(bet_slider: i64, bluff_slider: i64) -> (String, String, String) {
    let pot = 100.0_f64;
    let bet = bet_slider as f64;
    let bluff = bluff_slider as f64 / 100.0;
    let bet_lbl = format!("${}", bet as i64);
    let bluff_lbl = format!("{}%", (bluff * 100.0) as i64);
    let ev_call = bluff * (pot + bet) + (1.0 - bluff) * (-bet);
    let indiff = pot / (pot + bet);
    let verdict = if (bluff - indiff).abs() < 0.02 {
        "Hero is indifferent — pure game theory."
    } else if bluff > indiff {
        "Hero PROFITS by calling (villain over-bluffs)."
    } else {
        "Hero LOSES by calling (villain under-bluffs)."
    };
    let nb = "&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;";
    let text = format!(
        "Pot $100, bet ${}<br><br>EV(call) = bluff% * (pot + bet) - (1-bluff%) * bet<br>{nb}= {} * {} + {} * ({})<br>{nb}= <b>${}</b><br><br>EV(fold) = <b>$0.00</b><br><br>Indifference bluff% = pot / (pot + bet) = {}%<br><br><b>{verdict}</b>",
        fmt_f(bet, 0, false, false),
        fmt_f(bluff, 2, false, false),
        fmt_f(pot + bet, 0, false, false),
        fmt_f(1.0 - bluff, 2, false, false),
        fmt_f(-bet, 0, false, false),
        fmt_f(ev_call, 2, true, false),
        fmt_f(indiff * 100.0, 1, false, false),
    );
    (bet_lbl, bluff_lbl, text)
}

pub struct MttDrill {
    round: i64,
    eq: f64,
    pub scenario: String,
    pub feedback: Vec<String>,
}

impl MttDrill {
    pub fn new(rng: &mut PyRandom) -> MttDrill {
        let mut m = MttDrill { round: 0, eq: 0.0, scenario: String::new(), feedback: vec![] };
        m.next(rng);
        m
    }

    pub fn next(&mut self, rng: &mut PyRandom) {
        self.eq = rng.uniform(0.30, 0.55);
        self.scenario = format!("Hero equity if called: {}%   (Pot odds say call if eq > 30% in chips.)", fmt_f(self.eq * 100.0, 0, false, false));
    }

    pub fn answer(&mut self, choice: &str) {
        let eq = self.eq;
        self.round += 1;
        let chip_ev = eq * 1.0 - (1.0 - eq) * 1.0;
        let icm_ev = eq * 0.5 - (1.0 - eq) * 1.0;
        let correct = if icm_ev > 0.0 { "call" } else { "fold" };
        let verdict = if choice == correct {
            "<span style='color:#8f8'>Correct (ICM-wise).</span>"
        } else {
            "<span style='color:#f77'>Off — the chip-EV answer differs from the $-EV one.</span>"
        };
        self.feedback.push(format!(
            "<b>Round {}</b> [eq {}%, you {}] — {verdict}<br>Chip-EV  (call) = {} stacks<br>$-EV    (call) ≈ {} stack-equivalents (ICM bubble premium subtracted)<br>On the bubble, losing chips costs the pay-jump from min-cash you almost have. The correct call threshold rises from chip-EV-neutral to noticeably above (~10-15 percentage points of equity).<br>————<br>",
            self.round,
            fmt_f(eq * 100.0, 0, false, false),
            choice.to_uppercase(),
            fmt_f(chip_ev, 2, true, false),
            fmt_f(icm_ev, 2, true, false),
        ));
    }
}

pub fn variance_body(s: &SessionStats, bankroll: f64) -> String {
    let (lo, hi) = s.edge_confidence_interval();
    let ror = s.risk_of_ruin(bankroll);
    let ror_txt = match ror {
        Some(r) => format!("{}%", fmt_f(r * 100.0, 1, false, false)),
        None => format!("needs {} hands ({} so far)", crate::logic::ROR_MIN_HANDS, s.lifetime_hands),
    };
    let kelly = s.kelly_fraction();
    let rec_buyin = f64::max(20.0, kelly * bankroll * 0.5);
    format!(
        "<b>Session</b><br>  Hands:           {}<br>  bb/100:          {}<br>  σ (per hand $):  {}<br><br><b>Lifetime</b> (persists across launches)<br>  Hands:           {}<br>  Net profit:      ${}<br>  bb/100:          {}<br>  σ:               {}<br>  Edge 95% CI:     [{}, {}] bb/100<br>  Risk of Ruin:    <b>{ror_txt}</b> (exp(-2μB/σ²))<br>  Growth-optimal fraction:  {}  →  half-size buy-in ≈ <b>${}</b><br><br><b>Bankroll separation</b><br>  Bankroll:        ${}<br>  Floor at NL$1/$2 (20 buy-ins of $400): ${}<br>  Withdrawals: profit only — keep the cushion.<br>",
        s.session_hands(),
        fmt_f(s.session_bb_per_100(), 1, true, false),
        fmt_f(s.session_std(), 2, false, false),
        s.lifetime_hands,
        fmt_f(s.lifetime_profit, 0, true, true),
        fmt_f(s.lifetime_bb_per_100(), 1, true, false),
        fmt_f(s.lifetime_std(), 2, false, false),
        fmt_f(lo, 1, true, false),
        fmt_f(hi, 1, true, false),
        fmt_f(kelly, 3, false, false),
        fmt_f(rec_buyin, 0, false, true),
        fmt_f(bankroll, 0, false, true),
        fmt_f(400.0 * 20.0, 0, false, true),
    )
}

#[derive(Clone, Debug)]
pub struct ClassStat {
    pub hands_seen: i64,
    pub hands_played: i64,
    pub hands_won: i64,
    pub hands_lost: i64,
    pub net_cash: Num,
}

fn num_repr_signed(n: Num, width: usize) -> String {
    let s = match n {
        Num::I(i) => format!("{i:+}"),
        Num::F(f) => {
            let r = crate::pystats::float_repr(f);
            if r.starts_with('-') { r } else { format!("+{r}") }
        }
    };
    format!("{s:>width$}")
}

pub const HAND_CLASS_HEAD: [&str; 6] = ["Hand", "Seen", "Won", "Lost", "NetCash", "bb/100"];

pub fn hand_class_rows(stats: &[(String, ClassStat)], bb_amount: f64) -> Vec<[String; 6]> {
    let mut ranked: Vec<&(String, ClassStat)> = stats.iter().collect();
    ranked.sort_by(|a, b| (-a.1.net_cash.as_f64()).partial_cmp(&(-b.1.net_cash.as_f64())).unwrap_or(std::cmp::Ordering::Equal));
    ranked
        .into_iter()
        .take(50)
        .map(|(cls, s)| {
            let n = s.hands_played;
            let net = s.net_cash.as_f64();
            let bb100 = if n != 0 { (net / bb_amount / (n.max(1) as f64)) * 100.0 } else { 0.0 };
            [cls.clone(), s.hands_seen.to_string(), s.hands_won.to_string(), s.hands_lost.to_string(), num_repr_signed(s.net_cash, 0), fmt_f(bb100, 1, true, false)]
        })
        .collect()
}

pub fn hand_class_table(stats: &[(String, ClassStat)], bb_amount: f64) -> String {
    let mut rows = vec![format!("{:<6} {:>6} {:>5} {:>5} {:>10} {:>10}", "Hand", "Seen", "Won", "Lost", "NetCash", "bb/100"), "-".repeat(50)];
    let mut ranked: Vec<&(String, ClassStat)> = stats.iter().collect();
    ranked.sort_by(|a, b| (-a.1.net_cash.as_f64()).partial_cmp(&(-b.1.net_cash.as_f64())).unwrap_or(std::cmp::Ordering::Equal));
    for (cls, s) in ranked.into_iter().take(50) {
        let n = s.hands_played;
        let net = s.net_cash.as_f64();
        let bb100 = if n != 0 { (net / bb_amount / (n.max(1) as f64)) * 100.0 } else { 0.0 };
        rows.push(format!(
            "{:<6} {:>6} {:>5} {:>5} {} {:>10}",
            cls,
            s.hands_seen,
            s.hands_won,
            s.hands_lost,
            num_repr_signed(s.net_cash, 10),
            fmt_f(bb100, 1, true, false)
        ));
    }
    rows.join("\n")
}

pub const SEVEN: [&str; 7] = [
    "Realities of poker (accept variance)",
    "Play for the long term",
    "Process over outcomes",
    "Desensitize to money",
    "Leave ego at the door",
    "Remove emotion from decisions",
    "Continuous cycle of analysis",
];

pub struct Mindset;

impl Mindset {
    pub fn initial_emotion(stats: &SessionStats) -> i64 {
        match stats.emotion_at_start {
            Some(e) if e != 0 => e,
            _ => 7,
        }
    }

    pub fn log_emotion(stats: &mut SessionStats, rating: i64) {
        stats.emotion_log.push((stats.session_hands() as i64, rating));
        if stats.emotion_at_start.is_none() {
            stats.emotion_at_start = Some(rating);
        }
    }

    pub fn save_note(journal: &mut DecisionJournal, text: &str) -> bool {
        let t = text.trim();
        if t.is_empty() {
            return false;
        }
        journal.record(
            "",
            vec![("rationale".into(), crate::logic::Json::Str(t.to_string())), ("hand_number".into(), crate::logic::Json::Null)],
        );
        true
    }

    pub fn body(journal: &DecisionJournal, stats: &SessionStats) -> String {
        let n_entries = journal.pending.len();
        let n_emo = stats.emotion_log.len();
        let avg_emo = if n_emo > 0 { stats.emotion_log.iter().map(|(_, e)| *e as f64).sum::<f64>() / (n_emo.max(1) as f64) } else { 0.0 };
        let emo_start = match stats.emotion_at_start {
            Some(e) if e != 0 => e.to_string(),
            _ => "—".to_string(),
        };
        let dt: Vec<f64> = stats.decision_times.iter().copied().collect();
        let sd = if dt.len() > 1 { pstdev(&dt) } else { 0.0 };
        let statuses = [
            format!("{} hands seen — variance is real", stats.session_hands()),
            format!("Lifetime n = {}", stats.lifetime_hands),
            format!("{n_entries} journal note(s) this session"),
            "Buy-in fixed at start of hand".to_string(),
            format!("Emotion: {emo_start} → avg {}", fmt_f(avg_emo, 1, false, false)),
            format!("Decision-time σ: {}s", fmt_f(sd, 2, false, false)),
            format!("Decision-journal entries: {n_entries}"),
        ];
        let mut rows = vec!["<table cellpadding='6'>".to_string(), "<tr><th>Attitude</th><th>Status</th></tr>".to_string()];
        for (label, status) in SEVEN.iter().zip(statuses.iter()) {
            rows.push(format!("<tr><td><b>{label}</b></td><td>{status}</td></tr>"));
        }
        rows.push("</table>".to_string());
        rows.concat()
    }
}

pub fn calibration_facts(journal: &DecisionJournal) -> Option<(String, String, String)> {
    let preds = journal.session_predictions();
    if preds.is_empty() {
        return None;
    }
    let terms: Vec<Num> = preds.iter().map(|(p, a)| Num::F(c_pow(p - a, 2.0))).collect();
    let brier = py_sum(&terms) / preds.len() as f64;
    let calibration = 1.0 - 4.0 * brier;
    Some((preds.len().to_string(), fmt_f(brier, 4, false, false), fmt_f(calibration * 100.0, 1, false, false)))
}

pub const CALIBRATION_EMPTY: &str = "No predictions logged this session.  Each Hero action prompts you for predicted equity in the EV badge.  Predictions are scored by the calibration score (mean squared error), where 0 is perfect and 0.25 is chance.";
pub const CALIBRATION_NOTE: &str = "Closer to 0 = predictions match outcomes.  Same scoring rule used in weather forecasting and superforecaster research.";

pub fn calibration_body(journal: &DecisionJournal) -> String {
    match calibration_facts(journal) {
        None => format!("<i>{CALIBRATION_EMPTY}</i>"),
        Some((n, brier, cal)) => format!(
            "<b>Predictions:</b> {n}<br><b>Calibration score:</b> {brier}<br><b>Calibration:</b> {cal}%  (higher is better; 0% = chance)<br><br><i>{CALIBRATION_NOTE}</i>"
        ),
    }
}

pub fn range_narrowing_rows(history: &[String]) -> Vec<(String, String, &'static str)> {
    let mut rows = vec![];
    let mut range_pct = 100.0_f64;
    for act in history.iter().take(30) {
        let a = act.to_lowercase();
        if a.contains("fold") {
            continue;
        }
        let effect = if a.contains("raise") || a.contains("bet") {
            range_pct *= 0.25;
            "raise narrows"
        } else if a.contains("call") {
            range_pct *= 0.55;
            "call narrows"
        } else if a.contains("check") {
            range_pct *= 0.95;
            "check barely narrows"
        } else {
            continue;
        };
        rows.push((act.clone(), fmt_f(range_pct, 1, false, false), effect));
    }
    rows
}

pub fn range_narrowing(history: &[String]) -> String {
    let mut lines: Vec<String> = range_narrowing_rows(history)
        .into_iter()
        .map(|(act, pct, effect)| match effect {
            "raise narrows" => format!("  {act}  →  range ↓ to ~{pct}% of starting hands (raise narrows)"),
            e => format!("  {act}  →  range ↓ to ~{pct}% ({e})"),
        })
        .collect();
    if lines.is_empty() {
        lines.push("(no actions in this hand to narrow)".into());
    }
    lines.join("\n")
}

pub fn tilt_text(stats: &SessionStats) -> String {
    let (score, msg) = crate::logic::tilt_score(stats);
    let last: Vec<String> = {
        let v: Vec<f64> = stats.decision_times.iter().copied().collect();
        let tail = &v[v.len().saturating_sub(12)..];
        tail.iter().map(|d| format!("'{}s'", fmt_f(*d, 1, false, false))).collect()
    };
    format!("Tilt score: {score}/100\n\n{msg}\n\nDecision-time series last 12: [{}]", last.join(", "))
}

pub fn tilt_parts(stats: &SessionStats) -> (String, String, Vec<String>) {
    let (score, msg) = crate::logic::tilt_score(stats);
    let v: Vec<f64> = stats.decision_times.iter().copied().collect();
    let tail = &v[v.len().saturating_sub(12)..];
    (score.to_string(), msg.to_string(), tail.iter().map(|d| format!("{}s", fmt_f(*d, 1, false, false))).collect())
}
