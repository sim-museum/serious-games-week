// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use crate::bots::calculate_current_stats;
use crate::cards::{evaluate, handtype, Card};
use crate::equity::{calc_equity_hidden, calc_multiway_equity, calc_multiway_equity_unknown};
use crate::game::{build_side_pots, Game, Player, BLIND_LEVELS, HANDS_PER_BLIND_LEVEL, STARTING_STACK, STREETS};
use crate::rng::PyRandom;
use crate::advisor::{tells_for, HandCounts, TellState};
use crate::logic::{tilt_score, SessionStats, ROR_MIN_HANDS};
use crate::pystats::Num;
use crate::tom::{hand_class, showdown_is_weak, HubInfo, HubStats, PlayerIn, StreetActions, TomOut, TomState, UpdateIn, WindowCtx};

pub const LIVELOCK_ACTIONS: usize = 200;

pub const OPEN_SEAT: &str = "Open seat";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Fixes {
    pub livelock_cap: bool,
    pub pool_keeps_guests: bool,
    pub guest_check: bool,
    pub guest_buyin: bool,
    pub piq_hand_reset: bool,
    pub short_allin_keeps_bet: bool,
    pub tom_raise_level: bool,
    pub tom_adapt: bool,
    pub unique_bot_names: bool,
    pub ev_basis: bool,
    pub tom_pane: bool,
    pub fixed_positions: bool,
    pub equity_bar: bool,
    pub god_all: bool,
    pub advice_ev: bool,
    pub guest_view: bool,
    pub guest_follow: bool,
    pub uncalled_pot: bool,
    pub guest_leaves: bool,
    pub aids_seen: bool,
}

impl Fixes {
    pub fn python() -> Fixes {
        Fixes { livelock_cap: false, pool_keeps_guests: false, guest_check: false, guest_buyin: false, piq_hand_reset: false, short_allin_keeps_bet: false, tom_raise_level: false, tom_adapt: false, unique_bot_names: false, ev_basis: false, tom_pane: false, fixed_positions: false, equity_bar: false, god_all: false, advice_ev: false, guest_view: false, guest_follow: false, uncalled_pot: false, guest_leaves: false, aids_seen: false }
    }
}

impl Default for Fixes {
    fn default() -> Fixes {
        Fixes { livelock_cap: true, pool_keeps_guests: true, guest_check: true, guest_buyin: true, piq_hand_reset: true, short_allin_keeps_bet: true, tom_raise_level: true, tom_adapt: true, unique_bot_names: true, ev_basis: true, tom_pane: true, fixed_positions: true, equity_bar: true, god_all: true, advice_ev: true, guest_view: true, guest_follow: true, uncalled_pot: true, guest_leaves: true, aids_seen: true }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Need {
    None,
    Human,
    Bot(usize),
    NextCard,
    HandOver,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Start {
    Dealt,
    Blocked,
    HeroBusted,
    AllOpponentsOut,
    Unsupported,
}

#[derive(Clone, Debug, PartialEq)]
pub struct RangeNote {
    pub name: String,
    pub notation: String,
    pub action: String,
    pub combos: usize,
    pub map: crate::tom::Range,
}

#[derive(Clone, Debug, PartialEq)]
pub struct DecisionRanges {
    pub event: usize,
    pub seat: usize,
    pub equity: Option<f64>,
    pub ranges: Vec<RangeNote>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Ev {
    Act { seat: usize, action: char, amount: i64, pot: i64, stack: i64, to_call: i64, street: usize },
    StreetEnd { street: usize, pot: i64 },
    NextCard,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PotResult {
    pub label: String,
    pub amount: i64,
    pub winners: Vec<String>,
    pub uncalled: bool,
}

pub fn contested_pot(breakdown: &[PotResult]) -> i64 {
    breakdown.iter().filter(|p| !p.uncalled).map(|p| p.amount).sum()
}

#[derive(Clone, Debug)]
pub struct PanelRow {
    pub name: String,
    pub true_eq: Option<f64>,
    pub perceived_eq: Option<f64>,
    pub pot_odds: f64,
    pub active: bool,
    pub hero: bool,
    pub tells: String,
    pub thinks: Option<f64>,
    pub price: String,
}

#[derive(Clone, Debug, PartialEq)]
pub struct GodFigures {
    pub seat: usize,
    pub hand_number: i64,
    pub true_eq: Option<f64>,
    pub thinks: Option<f64>,
    pub pot_odds: f64,
    pub price: String,
    pub active: bool,
}

#[derive(Clone, Debug)]
pub struct SummaryRow {
    pub name: String,
    pub true_eq: Option<f64>,
    pub perceived_eq: f64,
    pub pot_odds: f64,
    pub active: bool,
    pub hero: bool,
    pub range_eq: Option<f64>,
}

pub struct Window {
    pub g: Game,
    pub pending: Need,
    pub waiting_for_human: bool,
    pub hand_in_progress: bool,
    pub at_showdown: bool,
    pub last_raiser: i64,
    pub spectating: bool,
    pub god_mode: bool,
    pub god_seats: Vec<usize>,
    pub show_stats: bool,
    cache_key: Option<String>,
    pub beat_defaults_unlocked: bool,
    pub randomize_bots_enabled: bool,
    pub fixes: Fixes,
    pub bot_preferences: Vec<String>,
    pub original_info: Vec<(String, String)>,
    pub engine_bots: bool,
    pub piq: Vec<Option<crate::piq_bots::PiqBot>>,
    pub piq_seed: Option<u128>,
    pub network_seats: Vec<usize>,
    pub open_seats: Vec<usize>,
    pub local_seats: Vec<usize>,
    pub game_over: Option<usize>,
    pub last_pot_breakdown: Vec<PotResult>,
    pub winner_nets: Vec<(String, i64)>,
    pub messages: Vec<String>,
    pub events: Vec<Ev>,
    pub decision_ranges: Vec<DecisionRanges>,
    pub street_end_msgs: Vec<(usize, usize)>,
    round_actions: usize,
    pub eq_trace: Vec<(char, i64, usize)>,
    pub tom: TomState,
    pub tom_visible: bool,
    pub tom_out: Option<TomOut>,
    pub ctx: WindowCtx,
    pub action_history: Vec<String>,
    pub street_actions: StreetActions,
    hero_entry_equity: Option<f64>,
    starting_169: Vec<i64>,
    pub stats_rows: Option<Vec<PanelRow>>,
    equity_cache: Vec<(usize, f64)>,
    pub tell_decision_times: Vec<(String, Vec<f64>)>,
    tell_last_action: Vec<(String, String)>,
    tell_bet_sizes_bb: Vec<(String, Vec<f64>)>,
    tell_shown: Vec<(String, Vec<String>)>,
    pub street_stats: Vec<(String, Vec<SummaryRow>)>,
    pub fold_equity: Vec<(String, String, f64)>,
    pub fold_streets: Vec<(String, String)>,
    pub sitting_out: Vec<usize>,
    pub rebuys: Vec<(String, i64)>,
    pub board_by_street: Vec<(String, Vec<Card>)>,
    pub pot_by_street: Vec<(String, i64)>,
    pub ev_badges: [Option<f64>; 4],
    pub ev_basis_text: [String; 4],
    pub session: SessionStats,
    pub bankroll: i64,
    pub tom_calls: usize,
    pub street_equities: Vec<(String, Vec<(String, f64)>)>,
    pub assists_used: Vec<(String, Vec<String>)>,
    pub assist_when: Vec<(String, String, String)>,
    pub tom_advice_seats: Vec<(usize, String)>,
    pub tom_advice_out: Vec<(usize, String)>,
    pub tom_trace: Vec<(String, usize, u64)>,
    pub log_on: bool,
    pub log_buf: String,
    pub table_stats: Vec<(String, TableStat)>,
    pub hole_stats: Vec<(String, HoleStat)>,
    game_status_logged: bool,
    original_players: Option<usize>,
    original_blinds: Option<(i64, i64)>,
    cur_hero_class: Option<String>,
    cur_hero_start: Option<i64>,
    all_in_seen: Vec<String>,
    pub range_acc: (i64, i64, i64),
    pub network_host: bool,
    pub preset_deck: Option<Vec<Card>>,
}

#[derive(Clone, Debug, Default)]
pub struct TableStat {
    pub hands_played: i64,
    pub hands_won: i64,
    pub showdowns_seen: i64,
    pub showdowns_won: i64,
    pub all_ins: i64,
}

#[derive(Clone, Debug, Default)]
pub struct HoleStat {
    pub hands_seen: i64,
    pub hands_played: i64,
    pub hands_won: i64,
    pub hands_lost: i64,
    pub cash_gained: i64,
    pub cash_lost: i64,
    pub net_cash: i64,
}

fn set_entry<T>(v: &mut Vec<(String, T)>, key: &str, val: T) {
    match v.iter_mut().find(|(k, _)| k == key) {
        Some(e) => e.1 = val,
        None => v.push((key.to_string(), val)),
    }
}

fn push_capped(v: &mut Vec<(String, Vec<f64>)>, name: &str, x: f64, cap: usize) {
    match v.iter_mut().find(|(n, _)| n == name) {
        Some((_, list)) => {
            list.push(x);
            if list.len() > cap {
                list.remove(0);
            }
        }
        None => v.push((name.to_string(), vec![x])),
    }
}

fn cards_key(c: &[Card]) -> String {
    c.iter().map(|x| x.to_string()).collect::<Vec<_>>().join(" ")
}

fn first_names(initial: char) -> &'static [&'static str] {
    match initial.to_ascii_uppercase() {
        'A' => &["Andrew", "Anna", "Akira", "Amara", "Anton", "Aisha", "Arjun", "Astrid"],
        'B' => &["Bruno", "Bianca", "Bao", "Bella", "Boris", "Beatriz", "Bjorn", "Bimala"],
        'C' => &["Carlos", "Chloe", "Chen", "Camila", "Cyrus", "Chidi", "Clara", "Callum"],
        'D' => &["Dario", "Dana", "Dmitri", "Daisy", "Dev", "Delia", "Dieter", "Dalia"],
        'E' => &["Emma", "Eli", "Elena", "Emeka", "Erik", "Esme", "Enzo", "Eun"],
        'F' => &["Fiona", "Felix", "Farah", "Fabio", "Freya", "Femi", "Franco", "Fumi"],
        'G' => &["Gina", "Gustav", "Gita", "Goran", "Grace", "Gael", "Greta", "Gaurav"],
        'H' => &["Hana", "Hugo", "Hassan", "Helga", "Hiro", "Hope", "Hector", "Hye"],
        'I' => &["Ian", "Ida", "Igor", "Imani", "Irene", "Ivo", "Ishaan", "Iris"],
        'J' => &["Jun", "Julia", "Jamal", "Jana", "Joaquin", "Jade", "Jonas", "Jiya"],
        'K' => &["Kai", "Katya", "Kofi", "Kira", "Karim", "Kenta", "Klara", "Kiran"],
        'L' => &["Lena", "Leo", "Layla", "Lars", "Luis", "Lian", "Livia", "Lakshmi"],
        'M' => &["Maya", "Mateo", "Mei", "Moses", "Marta", "Malik", "Mina", "Magnus"],
        'N' => &["Nora", "Nikolai", "Nia", "Nabil", "Noor", "Nils", "Naomi", "Nuno"],
        'O' => &["Olivia", "Omar", "Oksana", "Otto", "Orla", "Oscar", "Ola", "Odile"],
        'P' => &["Priya", "Pablo", "Petra", "Pavel", "Paloma", "Pierre", "Poppy", "Pei"],
        'Q' => &["Quinn", "Qiana", "Quentin", "Qasim", "Quincy", "Quirin"],
        'R' => &["Rosa", "Rahul", "Rika", "Ruben", "Ruth", "Rashid", "Rania", "Remy"],
        'S' => &["Sarah", "Sven", "Sana", "Santiago", "Selma", "Sota", "Sasha", "Sunil"],
        'T' => &["Tim", "Tara", "Tomas", "Tessa", "Tariq", "Thea", "Takeshi", "Tunde"],
        'U' => &["Uma", "Ulrich", "Ugo", "Una", "Usman", "Ulla"],
        'V' => &["Vera", "Victor", "Vikram", "Valeria", "Viktor", "Vesna", "Vanya", "Vito"],
        'W' => &["Wanda", "Wei", "Walter", "Wanjiru", "Willa", "Wendell", "Wren", "Wojtek"],
        'X' => &["Xavier", "Xenia", "Xiomara", "Xander", "Xin", "Ximena"],
        'Y' => &["Yara", "Yusuf", "Yuki", "Yvonne", "Yaw", "Yelena", "Yosef", "Yael"],
        'Z' => &["Zara", "Zoltan", "Zoe", "Zane", "Zainab", "Zeno", "Zora", "Zhen"],
        _ => &[],
    }
}

fn new_bot_name(used: &[String], name: &str) -> Option<String> {
    let (style, first) = name.split_once(' ')?;
    let initial = first.chars().next()?;
    first_names(initial)
        .iter()
        .map(|f| format!("{style} {f}"))
        .find(|cand| !used.iter().any(|u| u == cand))
}

fn disambiguate(used: &mut Vec<String>, name: &str, seat: usize, fixes: &Fixes) -> String {
    if !used.iter().any(|u| u == name) {
        used.push(name.to_string());
        return name.to_string();
    }
    if fixes.unique_bot_names {
        if let Some(cand) = new_bot_name(used, name) {
            used.push(cand.clone());
            return cand;
        }
    }
    let cand = format!("{name} (#{})", seat + 1);
    used.push(cand.clone());
    cand
}

impl Window {
    pub fn new(players: Vec<Player>) -> Window {
        let original_info: Vec<(String, String)> = players.iter().map(|p| (p.name.clone(), p.style.clone())).collect();
        let bot_preferences = vec!["default".to_string(); players.len()];
        Window {
            bot_preferences,
            original_info,
            engine_bots: true,
            piq: vec![],
            piq_seed: None,
            g: Game::new(players),
            pending: Need::None,
            waiting_for_human: false,
            hand_in_progress: false,
            at_showdown: false,
            last_raiser: -1,
            spectating: false,
            god_mode: false,
            god_seats: vec![],
            show_stats: false,
            cache_key: None,
            beat_defaults_unlocked: false,
            randomize_bots_enabled: true,
            fixes: Fixes::default(),
            network_seats: vec![],
            open_seats: vec![],
            local_seats: vec![],
            game_over: None,
            last_pot_breakdown: vec![],
            winner_nets: vec![],
            messages: vec![],
            events: vec![],
            decision_ranges: vec![],
            round_actions: 0,
            street_end_msgs: vec![],
            eq_trace: vec![],
            tom: TomState::default(),
            tom_visible: false,
            tom_out: None,
            ctx: WindowCtx::default(),
            action_history: vec![],
            street_actions: vec![],
            hero_entry_equity: None,
            starting_169: vec![],
            tom_calls: 0,
            street_equities: vec![],
            assists_used: vec![],
            assist_when: vec![],
            tom_advice_seats: vec![],
            tom_advice_out: vec![],
            tom_trace: vec![],
            stats_rows: None,
            ev_badges: [None; 4],
            ev_basis_text: Default::default(),
            session: SessionStats::new(0, 0.0, 0.0),
            bankroll: 2000,
            street_stats: vec![],
            fold_equity: vec![],
            fold_streets: vec![],
            sitting_out: vec![],
            rebuys: vec![],
            board_by_street: vec![],
            pot_by_street: vec![],
            equity_cache: vec![],
            tell_decision_times: vec![],
            tell_last_action: vec![],
            tell_bet_sizes_bb: vec![],
            tell_shown: vec![],
            log_on: false,
            log_buf: String::new(),
            table_stats: vec![],
            hole_stats: vec![],
            game_status_logged: false,
            original_players: None,
            original_blinds: None,
            cur_hero_class: None,
            cur_hero_start: None,
            all_in_seen: vec![],
            range_acc: (0, 0, 0),
            network_host: false,
            preset_deck: None,
        }
    }

    fn wl(&mut self, msg: &str) {
        if self.log_on {
            self.log_buf.push_str(msg);
            self.log_buf.push('\n');
        }
    }

    fn cards_text(c: &[Card]) -> String {
        c.iter().map(|x| x.to_string()).collect::<Vec<_>>().join(" ")
    }

    pub fn enable_log(&mut self) {
        self.log_on = true;
        let t = crate::textmode::now_parts();
        let eq = "=".repeat(60);
        self.log_buf.push_str(&format!(
            "{eq}\nPOKER LEARNING GAME - SESSION LOG\nStarted: {:04}-{:02}-{:02} {:02}:{:02}:{:02}\n{eq}\n\n",
            t[0], t[1], t[2], t[3], t[4], t[5]
        ));
    }

    pub fn take_log(&mut self) -> String {
        std::mem::take(&mut self.log_buf)
    }

    fn table_stat(&mut self, name: &str) -> &mut TableStat {
        let i = match self.table_stats.iter().position(|(n, _)| n == name) {
            Some(i) => i,
            None => {
                self.table_stats.push((name.to_string(), TableStat::default()));
                self.table_stats.len() - 1
            }
        };
        &mut self.table_stats[i].1
    }

    fn hole_stat(&mut self, cls: &str) -> &mut HoleStat {
        let i = match self.hole_stats.iter().position(|(n, _)| n == cls) {
            Some(i) => i,
            None => {
                self.hole_stats.push((cls.to_string(), HoleStat::default()));
                self.hole_stats.len() - 1
            }
        };
        &mut self.hole_stats[i].1
    }

    fn record_all_in(&mut self, name: &str) {
        if self.all_in_seen.iter().any(|n| n == name) {
            return;
        }
        self.all_in_seen.push(name.to_string());
        self.table_stat(name).all_ins += 1;
    }

    fn log_game_status(&mut self) {
        let (sb, bb) = BLIND_LEVELS[self.g.blind_level];
        let hn = self.g.hand_number;
        let mut next_in = HANDS_PER_BLIND_LEVEL - (hn % HANDS_PER_BLIND_LEVEL);
        if next_in == HANDS_PER_BLIND_LEVEL {
            next_in = 0;
        }
        let next_marker = if self.g.blind_level < BLIND_LEVELS.len() - 1 {
            format!("Hand #{}", hn + next_in)
        } else {
            "Max blinds reached".to_string()
        };
        if self.original_players.is_none() {
            self.original_players = Some(self.g.players.iter().filter(|p| p.stack > 0).count());
            self.original_blinds = Some((sb, bb));
        }
        let current = self.g.players.iter().filter(|p| p.stack > 0).count();
        let label = if self.network_host { "PokerIQ Network (Host)" } else { "PokerIQ Local" };
        let ob = self.original_blinds.unwrap_or((sb, bb));
        self.wl("\n=== GAME STATUS ===");
        self.wl(&format!("  Game Name: {label}"));
        self.wl("  Game Type: Texas Hold 'em");
        self.wl("  Limit Type: No Limit");
        self.wl(&format!("  Starting Chips: ${STARTING_STACK}"));
        self.wl(&format!("  Hands Dealt: {hn}"));
        self.wl(&format!("  Next Blind Increase: {next_marker}"));
        self.wl(&format!("  # Players (Original/Current): {}/{current}", self.original_players.unwrap_or(0)));
        self.wl(&format!("  Blinds (Original/Current): ${}/${} \u{2192} ${sb}/${bb}", ob.0, ob.1));
        self.wl("  Ante: None");
        self.wl("  Limits: N/A");
        self.wl("===================\n");
    }

    fn log_chip_count(&mut self) {
        self.wl("--- CHIP COUNT ---");
        for i in 0..self.g.players.len() {
            let l = format!("  {}: ${}", self.g.players[i].name, self.g.players[i].stack);
            self.wl(&l);
        }
    }

    fn log_table_stats(&mut self) {
        self.wl("\n=== TABLE STATS ===");
        self.wl(&format!(
            "  {:<16} {:>10} {:>14} {:>11} {:>20} {:>9}",
            "Name", "Status", "Hands Played", "Hands Won", "Showdowns W/Total", "All Ins"
        ));
        for i in 0..self.g.players.len() {
            let (name, stack) = (self.g.players[i].name.clone(), self.g.players[i].stack);
            let ts = self.table_stats.iter().find(|(n, _)| *n == name).map(|(_, t)| t.clone()).unwrap_or_default();
            let short: String = name.chars().take(16).collect();
            let l = format!(
                "  {:<16} {:>10} {:>14} {:>11} {:>20} {:>9}",
                short,
                format!("${stack}"),
                ts.hands_played,
                ts.hands_won,
                format!("{}/{}", ts.showdowns_won, ts.showdowns_seen),
                ts.all_ins
            );
            self.wl(&l);
        }
        self.wl("===================\n");
    }

    fn log_hole_card_stats(&mut self) {
        if self.hole_stats.is_empty() {
            return;
        }
        self.wl("\n=== HOLE CARD STATS (Hero) ===");
        self.wl(&format!(
            "  {:<5} {:>5} {:>7} {:>5} {:>5} {:>13} {:>11} {:>9}",
            "Hand", "Seen", "Played", "Won", "Lost", "Cash Gained", "Cash Lost", "Net"
        ));
        let mut rows = self.hole_stats.clone();
        rows.sort_by(|a, b| b.1.net_cash.cmp(&a.1.net_cash).then_with(|| a.0.cmp(&b.0)));
        for (cls, st) in rows {
            let l = format!(
                "  {:<5} {:>5} {:>7} {:>5} {:>5} {:>13} {:>11} {:>9}",
                cls,
                st.hands_seen,
                st.hands_played,
                st.hands_won,
                st.hands_lost,
                format!("${}", st.cash_gained),
                format!("${}", st.cash_lost),
                format!("${:+}", st.net_cash)
            );
            self.wl(&l);
        }
        self.wl("============================\n");
    }

    fn log_range_accuracy(&mut self) {
        if !self.log_on || self.tom.final_range_estimates.is_empty() {
            return;
        }
        let mut results: Vec<String> = vec![];
        for i in 0..self.g.players.len() {
            let p = &self.g.players[i];
            if p.style == "human" || p.hand.is_empty() {
                continue;
            }
            let Some((_, range)) = self.tom.final_range_estimates.iter().find(|(n, _)| *n == p.name) else { continue };
            let cards: Vec<String> = p.hand.iter().map(|c| c.to_string()).collect();
            let Some(notation) = crate::advisor::hand_to_range_notation(&cards) else { continue };
            let weight = range.get(&notation).unwrap_or(0.0);
            self.range_acc.2 += 1;
            if weight >= 0.3 {
                self.range_acc.0 += 1;
                results.push(format!("  {}: {notation} IN RANGE (weight={:.1}%)", p.name, weight * 100.0));
            } else {
                self.range_acc.1 += 1;
                results.push(format!("  {}: {notation} NOT IN RANGE (weight={:.1}%)", p.name, weight * 100.0));
            }
        }
        if !results.is_empty() {
            self.wl("\n[RANGE ACCURACY CHECK]");
            for r in results {
                self.wl(&r);
            }
            let (hits, _, total) = self.range_acc;
            if total > 0 {
                let pct = hits as f64 / total as f64 * 100.0;
                self.wl(&format!("  Session accuracy: {hits}/{total} ({pct:.1}%)"));
            }
        }
    }

    pub fn log_session_summary(&mut self) {
        if !self.log_on {
            return;
        }
        self.wl(&format!("\n{}", "#".repeat(60)));
        self.wl("SESSION SUMMARY");
        self.wl(&"#".repeat(60));
        self.log_table_stats();
        self.log_hole_card_stats();
        self.log_chip_count();
        let t = crate::textmode::now_parts();
        self.wl(&format!("Ended: {:04}-{:02}-{:02} {:02}:{:02}:{:02}", t[0], t[1], t[2], t[3], t[4], t[5]));
    }

    pub fn log_buy_in(&mut self, name: &str, amount: i64, stack: i64) {
        self.wl(&format!("  [BUY-IN] {name} added ${amount} \u{2192} stack ${stack}"));
    }

    pub fn record_assist(&mut self, assist: &str) {
        if !self.g.players[0].active {
            return;
        }
        let name = if self.g.players[0].name.is_empty() { "Hero".to_string() } else { self.g.players[0].name.clone() };
        self.add_assist(&name, assist);
    }

    fn record_assist_at_deal(&mut self, assist: &str) {
        let name = if self.g.players[0].name.is_empty() { "Hero".to_string() } else { self.g.players[0].name.clone() };
        self.add_assist_at(&name, assist, "from the deal");
    }

    pub fn add_assist(&mut self, name: &str, assist: &str) {
        let when = match (self.hand_in_progress, self.g.street_idx) {
            (true, 0) => "before the flop".to_string(),
            (true, st) => format!("from {}", crate::aids::street_words(st)),
            _ => "from the deal".to_string(),
        };
        self.add_assist_at(name, assist, &when);
    }

    pub fn add_assist_on(&mut self, name: &str, assist: &str, street: usize) {
        let when = if street == 0 { "before the flop".to_string() } else { format!("from {}", crate::aids::street_words(street)) };
        self.add_assist_at(name, assist, &when);
    }

    pub fn assists_with_moments(&self) -> Vec<(String, Vec<String>)> {
        if !self.fixes.aids_seen {
            return self.assists_used.iter().map(|(n, v)| (n.clone(), { let mut v = v.clone(); v.sort(); v })).collect();
        }
        self.assists_used
            .iter()
            .map(|(n, v)| {
                let mut v: Vec<String> = v
                    .iter()
                    .map(|a| match self.assist_when.iter().find(|(wn, wa, _)| wn == n && wa == a) {
                        Some((_, _, w)) => format!("{a} ({w})"),
                        None => a.clone(),
                    })
                    .collect();
                v.sort();
                (n.clone(), v)
            })
            .collect()
    }

    fn add_assist_at(&mut self, name: &str, assist: &str, when: &str) {
        if crate::aids::not_an_aid(assist) {
            return;
        }
        if !self.assist_when.iter().any(|(n, a, _)| n == name && a == assist) {
            self.assist_when.push((name.to_string(), assist.to_string(), when.to_string()));
        }
        self.add_assist_list(name, assist);
    }

    fn add_assist_list(&mut self, name: &str, assist: &str) {
        if crate::aids::not_an_aid(assist) {
            return;
        }
        match self.assists_used.iter_mut().find(|(n, _)| n == name) {
            Some((_, v)) => {
                if !v.iter().any(|a| a == assist) {
                    v.push(assist.to_string());
                }
            }
            None => self.assists_used.push((name.to_string(), vec![assist.to_string()])),
        }
    }

    pub fn toggle_god_mode(&mut self, on: bool) {
        let was = self.god_mode && !self.spectating;
        self.god_mode = on;
        if on {
            self.record_assist("God Mode");
        }
        if self.fixes.god_all && was != on && !self.spectating {
            let name = self.g.players.first().map(|p| p.name.clone()).unwrap_or_default();
            self.log_god_switch(&name, on);
        }
        if on {
            self.tom_visible = false;
        }
    }

    fn log_god_switch(&mut self, name: &str, on: bool) {
        let hand = self.g.hand_number;
        self.wl(&format!("  [GOD MODE] {name} turned God Mode {} (hand #{hand})", if on { "on" } else { "off" }));
    }

    pub fn seat_god_on(&self, seat: usize) -> bool {
        if seat == 0 { self.god_mode && !self.spectating } else { self.god_seats.contains(&seat) }
    }

    pub fn god_on_seats(&self) -> Vec<usize> {
        let mut v: Vec<usize> = (0..self.g.players.len()).filter(|&s| self.seat_god_on(s)).collect();
        v.dedup();
        v
    }

    pub fn set_seat_god(&mut self, seat: usize, on: bool) {
        if seat == 0 {
            self.toggle_god_mode(on);
            return;
        }
        if !self.fixes.god_all {
            return;
        }
        let human = seat < self.g.players.len() && (self.network_seats.contains(&seat) || self.local_seats.contains(&seat));
        if on && !human {
            return;
        }
        if self.god_seats.contains(&seat) == on {
            return;
        }
        if on {
            self.god_seats.push(seat);
            self.god_seats.sort();
        } else {
            self.god_seats.retain(|s| *s != seat);
        }
        let Some(p) = self.g.players.get(seat) else { return };
        let (name, active) = (p.name.clone(), p.active && !p.hand.is_empty());
        if on && active {
            self.add_assist(&name, "God Mode");
        }
        self.log_god_switch(&name, on);
    }

    pub fn god_key(&self, seat: usize) -> String {
        let hands: Vec<String> = self.g.players.iter().map(|p| if p.active { cards_key(&p.hand) } else { String::new() }).collect();
        let p = self.g.players.get(seat);
        format!(
            "{}|{}|{}|{}|{}|{}|{}",
            self.g.hand_number,
            cards_key(&self.g.board),
            hands.join(";"),
            self.g.pot,
            self.g.current_bet,
            p.map(|p| p.bet_in_round).unwrap_or(0),
            self.events.len()
        )
    }

    pub fn god_figures(&self, seat: usize) -> GodFigures {
        let p = &self.g.players[seat];
        let active = p.active && p.hand.len() >= 2;
        let to_call = (self.g.current_bet - p.bet_in_round).max(0);
        let pot_odds = if self.g.pot + to_call > 0 { to_call as f64 / (self.g.pot + to_call) as f64 } else { 0.0 };
        let mut f = GodFigures { seat, hand_number: self.g.hand_number, true_eq: None, thinks: None, pot_odds, price: self.price_text(seat), active };
        if !active {
            return f;
        }
        let seats: Vec<usize> = (0..self.g.players.len()).filter(|&i| self.g.players[i].active && !self.g.players[i].hand.is_empty()).collect();
        let hands: Vec<Vec<Card>> = seats.iter().map(|&i| self.g.players[i].hand.clone()).collect();
        let key = self.god_key(seat);
        let mut h: u64 = 0xcbf2_9ce4_8422_2325;
        for b in key.bytes().chain([seat as u8]) {
            h ^= b as u64;
            h = h.wrapping_mul(0x0100_0000_01b3);
        }
        let mut rng = PyRandom::new(h as u128);
        let eq = calc_multiway_equity(&hands, &self.g.board, 1000, &mut rng);
        f.true_eq = seats.iter().position(|&s| s == seat).and_then(|i| eq.get(i).copied());
        let others = self.g.players.iter().enumerate().filter(|(j, q)| *j != seat && q.active).count();
        let random_eq = calc_equity_hidden(&p.hand, &self.g.board, 400, others.max(1), &mut rng);
        f.thinks = self.thinks_of(seat, true, random_eq);
        f
    }

    pub fn toggle_stats(&mut self, on: bool, rng: &mut PyRandom) {
        self.show_stats = on;
        if on {
            self.record_assist("Show Tells");
        }
        if on {
            self.tom_visible = false;
        }
        self.update_stats_display(rng);
    }

    pub fn toggle_tom(&mut self, on: bool, rng: &mut PyRandom) {
        self.tom_visible = on;
        if on {
            self.update_theory_of_mind(rng);
        }
    }

    pub fn set_range_mode(&mut self, mode: &str, rng: &mut PyRandom) {
        self.tom.range_mode = mode.to_string();
        self.update_theory_of_mind(rng);
    }

    pub fn hero_position(&self) -> &'static str {
        let n = self.g.players.len();
        let dealer = self.g.dealer_idx;
        let sb = (dealer + 1) % n;
        let bb = (dealer + 2) % n;
        let out = |p: &Player| if self.fixes.fixed_positions { p.hand.is_empty() && !p.active } else { !p.active };
        let mut utg = (bb + 1) % n;
        while out(&self.g.players[utg]) && utg != bb {
            utg = (utg + 1) % n;
        }
        let mut co = (dealer + n - 1) % n;
        while out(&self.g.players[co]) && co != dealer {
            co = (co + n - 1) % n;
        }
        let hero = 0;
        if hero == dealer {
            "BTN"
        } else if hero == sb {
            "SB"
        } else if hero == bb {
            "BB"
        } else if hero == utg {
            "UTG"
        } else if hero == co {
            "CO"
        } else {
            "MP"
        }
    }

    pub fn update_theory_of_mind(&mut self, rng: &mut PyRandom) {
        if !self.tom_visible {
            return;
        }
        self.ctx.hub = Some(HubInfo {
            tilt_score: Some(tilt_score(&self.session).0),
            stats: Some(HubStats {
                bankroll: self.bankroll as f64,
                ror: self.session.risk_of_ruin(self.bankroll as f64),
                lifetime_hands: self.session.lifetime_hands,
                ror_min_hands: ROR_MIN_HANDS,
            }),
        });
        let position = self.hero_position();
        let street = if self.g.street_idx < STREETS.len() { STREETS[self.g.street_idx] } else { "River" };
        let bb = BLIND_LEVELS[self.g.blind_level].1;
        let players: Vec<PlayerIn> = self
            .g
            .players
            .iter()
            .map(|p| PlayerIn {
                name: p.name.clone(),
                style: p.style.clone(),
                active: p.active,
                stack: p.stack,
                total_invested: p.total_invested,
                hand: p.hand.iter().map(|c| c.to_string()).collect(),
            })
            .collect();
        let board: Vec<String> = self.g.board.iter().map(|c| c.to_string()).collect();
        let hero_hand: Vec<String> = self.g.players[0].hand.iter().map(|c| c.to_string()).collect();
        let inp = UpdateIn {
            players: &players,
            street,
            board: &board,
            hero_hand: &hero_hand,
            action_history: &self.action_history,
            pot: Some(self.g.pot),
            current_bet: self.g.current_bet,
            hero_bet: self.g.players[0].bet_in_round,
            hero_position: position,
            bb_amount: bb,
            street_actions: Some(&self.street_actions),
            window: Some(&self.ctx),
        };
        self.tom.raise_level_fix = self.fixes.tom_raise_level;
        self.tom.adapt_fix = self.fixes.tom_adapt;
        self.tom.pane_fix = self.fixes.tom_pane;
        self.tom.advice_ev_fix = self.fixes.advice_ev;
        self.tom.ev_scale = if self.fixes.ev_basis { 0.0 } else { 1.0 };
        let out = self.tom.update_analysis(&inp, rng);
        let adv = &crate::plain::original(&out.advisor_advice);
        self.tom_trace.push((
            out.equity_label.clone(),
            adv.chars().count(),
            adv.chars().map(|c| c as u64).sum::<u64>() % 1000003,
        ));
        self.tom_out = Some(out);
        self.tom_calls += 1;
        if self.fixes.ev_basis && self.waiting_for_human && self.pending == Need::Human {
            let h = &self.g.players[0];
            let to_call = (self.g.current_bet - h.bet_in_round).max(0);
            let enabled = [to_call > 0, to_call <= 0, to_call > 0, h.stack > to_call && self.raise_answerable(0)];
            self.compute_ev_badges(enabled, rng);
        }
        for (seat, name) in self.tom_advice_seats.clone() {
            if seat < self.g.players.len() {
                let text = crate::hand_text::tom_advice(&self.g, seat, &name, street);
                self.tom_advice_out.push((seat, text));
            }
        }
    }

    pub fn redacted_copy(&self, viewer: Option<usize>, hidden: &[usize]) -> Window {
        let mut players = self.g.players.clone();
        for &s in hidden {
            if let Some(p) = players.get_mut(s) {
                p.hand.clear();
            }
        }
        let hidden_names: Vec<String> = hidden.iter().filter_map(|&s| self.g.players.get(s).map(|p| p.name.clone())).collect();
        let viewer_name = viewer.and_then(|v| self.g.players.get(v)).map(|p| p.name.clone());
        let mut w = Window::new(players);
        w.fixes = self.fixes;
        {
            let (a, b) = (&mut w.g, &self.g);
            a.board = b.board.clone();
            a.pot = b.pot;
            a.dealer_idx = b.dealer_idx;
            a.current_bet = b.current_bet;
            a.street_idx = b.street_idx;
            a.hand_number = b.hand_number;
            a.blind_level = b.blind_level;
            a.last_raise_size = b.last_raise_size;
            a.sb_idx = b.sb_idx;
            a.bb_idx = b.bb_idx;
            a.starting_stacks = b.starting_stacks.clone();
        }
        w.hand_in_progress = self.hand_in_progress;
        w.at_showdown = self.at_showdown;
        w.network_seats = self.network_seats.clone();
        w.local_seats = self.local_seats.clone();
        w.messages = self.messages.clone();
        w.events = self.events.clone();
        w.street_end_msgs = self.street_end_msgs.clone();
        w.winner_nets = self.winner_nets.clone();
        w.last_pot_breakdown = self.last_pot_breakdown.clone();
        w.board_by_street = self.board_by_street.clone();
        w.pot_by_street = self.pot_by_street.clone();
        w.street_actions = self.street_actions.clone();
        w.assists_used = self.assists_used.clone();
        w.assist_when = self.assist_when.clone();
        w.decision_ranges = self.decision_ranges.iter().filter(|d| !hidden.contains(&d.seat)).cloned().collect();
        w.fold_streets = self.fold_streets.clone();
        w.rebuys = self.rebuys.clone();
        w.fold_equity = self.fold_equity.iter().filter(|(_, n, _)| !hidden_names.contains(n)).cloned().collect();
        w.street_equities = self.street_equities.iter().map(|(s, v)| (s.clone(), v.iter().filter(|(n, _)| !hidden_names.contains(n)).cloned().collect())).collect();
        w.street_stats = self
            .street_stats
            .iter()
            .map(|(s, rows)| {
                let rows = rows
                    .iter()
                    .map(|r| {
                        let mut r = r.clone();
                        if hidden_names.contains(&r.name) {
                            r.true_eq = None;
                            r.perceived_eq = 0.0;
                            r.pot_odds = 0.0;
                            r.range_eq = None;
                        }
                        if viewer_name.is_some() {
                            r.hero = viewer_name.as_deref() == Some(r.name.as_str());
                        }
                        r
                    })
                    .collect();
                (s.clone(), rows)
            })
            .collect();
        w
    }

    pub fn need(&self) -> Need {
        self.pending
    }

    pub fn reset_game(&mut self) {
        for p in &mut self.g.players {
            p.stack = STARTING_STACK;
            p.reset_for_hand();
        }
        self.g.hand_number = 0;
        self.g.dealer_idx = 0;
        self.g.pot = 0;
        self.action_history.clear();
        self.at_showdown = false;
        self.game_over = None;
        self.pending = Need::None;
    }

    fn stats(&mut self, seat: usize, god: bool, rng: &mut PyRandom) -> (f64, f64, i64) {
        let human = self.g.players[seat].style == "human";
        let others = self.g.players.iter().enumerate().filter(|(j, q)| *j != seat && q.active).count();
        if god && human {
            let villains = self
                .g
                .players
                .iter()
                .enumerate()
                .filter(|(j, q)| *j != seat && q.active && !q.hand.is_empty())
                .count();
            self.eq_trace.push(('p', 500, villains));
        } else {
            self.eq_trace.push(('h', 400, others.max(1)));
        }
        calculate_current_stats(&self.g, seat, god, rng)
    }

    fn multiway(&mut self, iterations: i64, rng: &mut PyRandom) -> Vec<(usize, f64)> {
        let seats: Vec<usize> = (0..self.g.players.len())
            .filter(|&i| self.g.players[i].active && !self.g.players[i].hand.is_empty())
            .collect();
        let hands: Vec<Vec<Card>> = seats.iter().map(|&i| self.g.players[i].hand.clone()).collect();
        if hands.is_empty() {
            return vec![];
        }
        self.eq_trace.push(('m', iterations, hands.len()));
        let unknown = self.g.players.iter().filter(|p| p.active && p.hand.is_empty()).count();
        let eq = if unknown > 0 {
            calc_multiway_equity_unknown(&hands, unknown, &self.g.board, iterations, rng)
        } else {
            calc_multiway_equity(&hands, &self.g.board, iterations, rng)
        };
        seats.into_iter().zip(eq).collect()
    }

    pub fn panel_rows_now(&mut self, rng: &mut PyRandom) -> Option<Vec<PanelRow>> {
        self.compute_stats_for_panel(rng)
    }

    pub fn tells_for(&self, name: &str) -> String {
        let find = |v: &Vec<(String, Vec<f64>)>| v.iter().find(|(n, _)| n == name).map(|(_, x)| x.clone());
        let history = self
            .ctx
            .history
            .history_of(name)
            .map(|h| h.iter().map(|(_, c)| HandCounts { seen: c.seen, played: c.played, raised: c.raised }).collect())
            .unwrap_or_default();
        tells_for(&TellState {
            decision_times: find(&self.tell_decision_times),
            last_action: self.tell_last_action.iter().find(|(n, _)| n == name).map(|(_, v)| v.clone()),
            bet_sizes_bb: find(&self.tell_bet_sizes_bb),
            history,
            shown: self.tell_shown.iter().find(|(n, _)| n == name).map(|(_, v)| v.clone()),
        })
    }

    pub fn record_decision_time(&mut self, name: &str, secs: f64) {
        push_capped(&mut self.tell_decision_times, name, secs, 20);
        if self.g.players.first().is_some_and(|p| p.name == name) {
            self.session.record_decision_time(secs);
        }
    }

    pub fn price_text(&self, seat: usize) -> String {
        if !self.fixes.equity_bar {
            return String::new();
        }
        let to_call = (self.g.current_bet - self.g.players[seat].bet_in_round).max(0);
        if to_call <= 0 {
            return String::new();
        }
        format!("${to_call} to call -> ${} pot after you call", self.g.pot + to_call)
    }

    fn thinks_of(&self, seat: usize, active: bool, random_eq: f64) -> Option<f64> {
        if !self.fixes.equity_bar || !active || self.g.players[seat].hand.len() < 2 {
            return None;
        }
        let d = self.ranges_at_decision(seat, true);
        Some(if d.ranges.is_empty() { random_eq } else { d.equity.unwrap_or(random_eq) })
    }

    pub fn perceived_of(&self, seat: usize) -> Option<f64> {
        let p = self.g.players.get(seat)?;
        if !p.active || p.hand.len() < 2 {
            return None;
        }
        let others = self.g.players.iter().enumerate().filter(|(j, q)| *j != seat && q.active).count();
        let key = format!("{}|{}|{}|{}|{}|{}", self.g.hand_number, self.g.street_idx, cards_key(&p.hand), cards_key(&self.g.board), others, seat);
        let mut h: u64 = 0xcbf2_9ce4_8422_2325;
        for b in key.bytes() {
            h ^= b as u64;
            h = h.wrapping_mul(0x0100_0000_01b3);
        }
        let mut rng = PyRandom::new(h as u128);
        let random_eq = calc_equity_hidden(&p.hand, &self.g.board, 400, others.max(1), &mut rng);
        if p.style == "human" || p.style == "network_human" {
            return self.thinks_of(seat, true, random_eq).or(Some(random_eq));
        }
        Some(random_eq)
    }

    fn compute_stats_for_panel(&mut self, rng: &mut PyRandom) -> Option<Vec<PanelRow>> {
        if !self.g.players.iter().any(|p| !p.hand.is_empty()) {
            return None;
        }
        let cards_allowed = self.god_mode || self.spectating;
        if cards_allowed {
            let active: Vec<&Player> = self.g.players.iter().filter(|p| p.active && !p.hand.is_empty()).collect();
            if !active.is_empty() {
                let key = format!(
                    "{}|{}",
                    cards_key(&self.g.board),
                    active.iter().map(|p| format!("{}:{}", p.name, cards_key(&p.hand))).collect::<Vec<_>>().join(";")
                );
                if self.cache_key.as_deref() != Some(key.as_str()) {
                    self.equity_cache = self.multiway(1000, rng);
                    self.cache_key = Some(key);
                }
            }
        }
        let mut rows = vec![];
        for i in 0..self.g.players.len() {
            let tells = if self.show_stats { self.tells_for(&self.g.players[i].name.clone()) } else { String::new() };
            let (name, active, hero) = {
                let p = &self.g.players[i];
                (p.name.clone(), p.active, p.style == "human")
            };
            if !self.g.players[i].hand.is_empty() {
                let (eq, pot_odds, _) = self.stats(i, false, rng);
                let price = self.price_text(i);
                if cards_allowed {
                    let t = self.equity_cache.iter().find(|(s, _)| *s == i).map(|(_, e)| *e).unwrap_or(0.0);
                    let thinks = if self.fixes.equity_bar { self.perceived_of(i) } else { self.thinks_of(i, active, eq) };
                    rows.push(PanelRow { name, true_eq: Some(t), perceived_eq: Some(eq), pot_odds, active, hero, tells, thinks, price });
                } else {
                    let thinks = if self.show_stats && self.fixes.equity_bar { self.perceived_of(i) } else if hero { self.thinks_of(i, active, eq) } else { None };
                    rows.push(PanelRow { name, true_eq: None, perceived_eq: None, pot_odds, active, hero, tells, thinks, price });
                }
            } else {
                rows.push(PanelRow { name, true_eq: None, perceived_eq: None, pot_odds: 0.0, active, hero, tells, thinks: None, price: String::new() });
            }
        }
        Some(rows)
    }

    fn spectator_record_snapshot(&mut self, rng: &mut PyRandom) {
        self.compute_stats_for_panel(rng);
    }

    fn update_stats_display(&mut self, rng: &mut PyRandom) {
        if self.show_stats {
            self.stats_rows = self.compute_stats_for_panel(rng);
        } else {
            self.stats_rows = None;
        }
    }

    fn log_action(&mut self, msg: String, include_stats: bool, rng: &mut PyRandom) {
        if self.spectating && self.g.street_idx < STREETS.len() {
            self.spectator_record_snapshot(rng);
        }
        let mut block = String::new();
        if include_stats && !self.g.players.is_empty() {
            for i in 0..self.g.players.len() {
                if self.g.players[i].active && !self.g.players[i].hand.is_empty() {
                    let (eq, po, _) = self.stats(i, true, rng);
                    block.push_str(&format!(
                        "    {:<15} Cards: {}  Equity: {:.1}%  PotOdds: {:.1}%\n",
                        self.g.players[i].name,
                        Self::cards_text(&self.g.players[i].hand),
                        eq * 100.0,
                        po * 100.0
                    ));
                }
            }
        }
        if self.log_on {
            self.log_buf.push_str(&msg);
            self.log_buf.push('\n');
            if include_stats && !self.g.players.is_empty() {
                self.log_buf.push_str("  [STATS]\n");
                self.log_buf.push_str(&block);
            }
        }
        self.messages.push(msg.clone());
        self.action_history.push(msg);
        self.update_theory_of_mind(rng);
    }

    fn note_fold_equity(&mut self, i: usize) {
        {
            let street = STREETS[self.g.street_idx.min(STREETS.len() - 1)].to_string();
            let name = self.g.players[i].name.clone();
            self.fold_streets.retain(|(_, n)| *n != name);
            self.fold_streets.push((street, name));
        }
        let seats: Vec<usize> = (0..self.g.players.len()).filter(|&k| self.g.players[k].active && self.g.players[k].hand.len() >= 2).collect();
        let Some(pos) = seats.iter().position(|&k| k == i) else { return };
        let hands: Vec<Vec<Card>> = seats.iter().map(|&k| self.g.players[k].hand.clone()).collect();
        let seed = (self.g.hand_number as u128) << 16 | (self.g.street_idx as u128) << 8 | i as u128;
        let mut rng = PyRandom::new(0x9e37_79b9_7f4a_7c15 ^ seed);
        let eq = if seats.len() < 2 { 1.0 } else { calc_multiway_equity(&hands, &self.g.board, 500, &mut rng).get(pos).copied().unwrap_or(0.0) };
        let street = STREETS[self.g.street_idx.min(STREETS.len() - 1)].to_string();
        let name = self.g.players[i].name.clone();
        self.fold_equity.retain(|(_, n, _)| *n != name);
        self.fold_equity.push((street, name, eq));
    }

    fn capture_street_stats(&mut self, rng: &mut PyRandom) {
        let street = STREETS[self.g.street_idx].to_string();
        let eq = self.multiway(500, rng);
        let mut rows = vec![];
        for i in 0..self.g.players.len() {
            let (name, active, hero) = {
                let p = &self.g.players[i];
                (p.name.clone(), p.active, p.style == "human")
            };
            if !self.g.players[i].hand.is_empty() {
                let (perceived, pot_odds, _) = self.stats(i, false, rng);
                let t = eq.iter().find(|(s, _)| *s == i).map(|(_, e)| *e).unwrap_or(0.0);
                let range_eq = if self.fixes.tom_adapt && active && self.g.players[i].hand.len() >= 2 {
                    let d = self.ranges_at_decision(i, hero);
                    if d.ranges.is_empty() { None } else { d.equity }
                } else {
                    None
                };
                rows.push(SummaryRow { name, true_eq: Some(t), perceived_eq: perceived, pot_odds, active, hero, range_eq });
            } else {
                rows.push(SummaryRow { name, true_eq: None, perceived_eq: 0.0, pot_odds: 0.0, active, hero, range_eq: None });
            }
        }
        set_entry(&mut self.street_stats, &street, rows);
        if !self.board_by_street.iter().any(|(k, _)| *k == street) {
            self.board_by_street.push((street.clone(), self.g.board.clone()));
        }
        let pot = if self.fixes.uncalled_pot { self.g.pot - crate::match_report::uncalled_excess(&self.g.players.iter().map(|p| p.total_invested).collect::<Vec<_>>()).1 } else { self.g.pot };
        set_entry(&mut self.pot_by_street, &street, pot);
    }

    pub fn start_hand(&mut self, rng: &mut PyRandom) -> Start {
        if self.hand_in_progress {
            return Start::Blocked;
        }
        if self.spectating {
            self.exit_spectator_mode();
        }
        self.hand_in_progress = true;
        self.g.hand_number += 1;
        self.messages.clear();
        self.action_history.clear();
        self.events.clear();
        self.decision_ranges.clear();
        self.street_end_msgs.clear();
        self.eq_trace.clear();
        self.tom_calls = 0;
        self.game_over = None;
        self.log_action("=== NEW HAND ===".to_string(), false, rng);
        self.wl(&format!("\n{}", "=".repeat(60)));
        if self.log_on {
            let l = format!("HAND #{} - {}", self.g.hand_number, crate::textmode::hms());
            self.wl(&l);
        }
        self.wl(&"=".repeat(60));
        self.street_actions.clear();
        self.street_stats.clear();
        self.fold_equity.clear();
        self.fold_streets.clear();
        self.board_by_street.clear();
        self.pot_by_street.clear();
        match self.preset_deck.take() {
            Some(cards) => self.g.deck = crate::cards::Deck { cards },
            None => {
                self.g.deck = crate::cards::Deck::new();
                self.g.deck.shuffle(rng);
            }
        }
        self.g.board.clear();
        self.g.pot = 0;
        self.g.current_bet = 0;
        self.g.street_idx = 0;
        self.last_raiser = -1;
        self.g.raises_this_round = 0;
        self.at_showdown = false;
        self.cache_key = None;
        self.equity_cache.clear();
        if !self.game_status_logged {
            self.log_game_status();
            self.game_status_logged = true;
        }
        for p in &mut self.g.players {
            p.reset_for_hand();
            if p.stack <= 0 {
                p.active = false;
            }
        }
        if self.g.hand_number == 1 {
            self.maybe_randomize_bots(rng);
        }
        self.mark_open_seats();
        self.g.starting_stacks = self.g.players.iter().map(|p| p.stack).collect();
        self.street_equities.clear();
        self.assists_used.clear();
        self.assist_when.clear();
        if self.fixes.piq_hand_reset {
            for b in self.piq.iter_mut().flatten() {
                b.reset_hand();
            }
        }
        if self.god_mode {
            self.record_assist_at_deal("God Mode");
        }
        if self.fixes.god_all {
            for s in self.god_seats.clone() {
                if s < self.g.players.len() {
                    let name = self.g.players[s].name.clone();
                    self.add_assist(&name, "God Mode");
                }
            }
            let on = self.god_on_seats();
            if !on.is_empty() {
                let names: Vec<String> = on.iter().filter_map(|&s| self.g.players.get(s).map(|p| p.name.clone())).collect();
                self.wl(&format!("  [GOD MODE] on at this deal: {}", names.join(", ")));
            }
        }
        if self.show_stats {
            self.record_assist_at_deal("Show Tells");
        }
        let others_here = self.fixes.guest_view && (!self.network_seats.is_empty() || !self.local_seats.is_empty());
        if self.g.players[0].stack <= 0 && !others_here {
            self.hand_in_progress = false;
            return Start::HeroBusted;
        }
        if self.g.count_active() < 2 {
            self.hand_in_progress = false;
            return Start::AllOpponentsOut;
        }
        let n = self.g.players.len();
        let active: Vec<usize> = (0..n).filter(|&i| self.g.players[i].active).collect();
        for _ in 0..2 {
            for &i in &active {
                let c = self.g.deck.deal(1)[0];
                self.g.players[i].hand.push(c);
            }
        }
        let l = format!("Dealer: {}", self.g.players[self.g.dealer_idx].name);
        self.wl(&l);
        self.wl("Hole Cards Dealt:");
        for &i in &active {
            let l = format!("  {}: {}", self.g.players[i].name, Self::cards_text(&self.g.players[i].hand));
            self.wl(&l);
        }
        self.ctx.history.hand_vpip_seen.clear();
        self.ctx.history.hand_pfr_seen.clear();
        for i in 0..n {
            let p = &self.g.players[i];
            if p.active && !p.hand.is_empty() {
                let key = hand_class(&p.hand.iter().map(|c| c.to_string()).collect::<Vec<_>>());
                let name = p.name.clone();
                self.ctx.history.bump_seen(&name, &key);
            }
        }
        for i in 0..n {
            if self.g.players[i].active {
                let name = self.g.players[i].name.clone();
                self.table_stat(&name).hands_played += 1;
            }
        }
        self.cur_hero_class = None;
        self.cur_hero_start = None;
        if !self.g.players[0].hand.is_empty() {
            let cls = hand_class(&self.g.players[0].hand.iter().map(|c| c.to_string()).collect::<Vec<_>>());
            self.hole_stat(&cls).hands_seen += 1;
            self.cur_hero_start = Some(self.g.players[0].stack);
            self.cur_hero_class = Some(cls);
        }
        self.all_in_seen.clear();
        self.starting_169 = self.g.players.iter().map(|p| p.stack).collect();
        self.hero_entry_equity = None;
        if !self.g.players[0].hand.is_empty() {
            self.eq_trace.push(('h', 120, 1));
            self.hero_entry_equity = Some(calc_equity_hidden(&self.g.players[0].hand.clone(), &[], 120, 1, rng));
        }
        let dealer = self.g.dealer_idx;
        let mut sb = (dealer + 1) % n;
        while !self.g.players[sb].active || self.g.players[sb].stack <= 0 {
            sb = (sb + 1) % n;
            if sb == dealer {
                break;
            }
        }
        let mut bb = (sb + 1) % n;
        while !self.g.players[bb].active || self.g.players[bb].stack <= 0 {
            bb = (bb + 1) % n;
            if bb == sb {
                break;
            }
        }
        self.g.sb_idx = sb;
        self.g.bb_idx = bb;
        let (sb_amount, bb_amount) = BLIND_LEVELS[self.g.blind_level];
        self.post_blind(sb, sb_amount, rng);
        self.post_blind(bb, bb_amount, rng);
        self.g.current_bet = bb_amount;
        if self.g.hand_number > 0
            && self.g.hand_number % HANDS_PER_BLIND_LEVEL == 0
            && self.g.blind_level < BLIND_LEVELS.len() - 1
        {
            self.g.blind_level += 1;
            let (a, b) = BLIND_LEVELS[self.g.blind_level];
            self.log_action(format!("*** BLINDS INCREASE: ${a}/${b} ***"), false, rng);
        }
        self.update_stats_display(rng);
        self.g.current_player_idx = (bb + 1) % n;
        self.betting_round_init(rng);
        Start::Dealt
    }

    fn post_blind(&mut self, i: usize, amount: i64, rng: &mut PyRandom) {
        let p = &mut self.g.players[i];
        let amount = p.stack.min(amount);
        p.stack -= amount;
        p.bet_in_round = amount;
        p.total_invested += amount;
        self.g.pot += amount;
        let name = p.name.clone();
        self.log_action(format!("{name} posts ${amount}"), false, rng);
    }

    fn betting_round_init(&mut self, rng: &mut PyRandom) {
        self.round_actions = 0;
        self.last_raiser = -1;
        self.g.raises_this_round = 0;
        self.g.last_raise_size = self.g.bb_amount();
        for p in &mut self.g.players {
            p.actions_this_round = 0;
        }
        self.process_next_player(rng);
    }

    fn needs_allin_runout_pause(&self) -> bool {
        if self.g.count_active() < 2 || self.g.count_active_with_chips() > 0 {
            return false;
        }
        self.g.street_idx < STREETS.len() - 1
    }

    fn await_next_card(&mut self) {
        self.waiting_for_human = true;
        self.pending = Need::NextCard;
    }

    fn process_next_player(&mut self, rng: &mut PyRandom) {
        if self.g.count_active() < 2 {
            self.end_hand(rng);
            return;
        }
        if self.g.count_active_with_chips() <= 1 {
            let with_chips: Vec<usize> =
                (0..self.g.players.len()).filter(|&i| self.g.players[i].active && self.g.players[i].stack > 0).collect();
            if let Some(&pi) = with_chips.first() {
                let to_call = self.g.current_bet - self.g.players[pi].bet_in_round;
                let first_act = self.g.players[pi].actions_this_round == 0 && !self.fixes.uncalled_pot;
                if to_call > 0 || first_act {
                } else {
                    if self.needs_allin_runout_pause() {
                        self.await_next_card();
                        return;
                    }
                    self.end_betting_round(rng);
                    return;
                }
            } else {
                if self.needs_allin_runout_pause() {
                    self.await_next_card();
                    return;
                }
                self.end_betting_round(rng);
                return;
            }
        }
        let n = self.g.players.len();
        let mut attempts = 0;
        while attempts < n {
            let idx = self.g.current_player_idx;
            let p = &self.g.players[idx];
            if p.active && p.stack > 0 {
                let to_call = self.g.current_bet - p.bet_in_round;
                if p.actions_this_round > 0 && to_call == 0 {
                    self.g.current_player_idx = (idx + 1) % n;
                    attempts += 1;
                    continue;
                }
                if p.style == "human" {
                    self.enable_human_actions(rng);
                } else {
                    self.pending = Need::Bot(idx);
                }
                return;
            }
            self.g.current_player_idx = (idx + 1) % n;
            attempts += 1;
        }
        self.end_betting_round(rng);
    }

    fn enable_human_actions(&mut self, rng: &mut PyRandom) {
        self.waiting_for_human = true;
        self.pending = Need::Human;
        let hero = &self.g.players[0];
        if hero.stack <= 0 {
            self.pending = Need::NextCard;
            return;
        }
        let to_call = (self.g.current_bet - hero.bet_in_round).max(0);
        let can_check = to_call <= 0;
        let raise_enabled = hero.stack > to_call && self.raise_answerable(0);
        let enabled = [!can_check, can_check, !can_check, raise_enabled];
        self.compute_ev_badges(enabled, rng);
        if self.fixes.advice_ev && self.tom_visible {
            self.update_theory_of_mind(rng);
        }
    }

    pub fn seat0_ev_badges_now(&mut self, my_turn: bool, rng: &mut PyRandom) {
        let h = &self.g.players[0];
        if !my_turn || h.hand.len() < 2 || h.stack <= 0 {
            self.ev_badges = [None; 4];
            self.ev_basis_text = Default::default();
            return;
        }
        let to_call = (self.g.current_bet - h.bet_in_round).max(0);
        let enabled = [to_call > 0, to_call <= 0, to_call > 0, h.stack > to_call && self.raise_answerable(0)];
        self.compute_ev_badges(enabled, rng);
    }

    pub fn raise_answerable(&self, seat: usize) -> bool {
        !self.fixes.uncalled_pot || self.g.players.iter().enumerate().any(|(i, p)| i != seat && p.active && p.stack > 0)
    }

    fn compute_ev_badges(&mut self, enabled: [bool; 4], rng: &mut PyRandom) {
        let (bb, pot) = (BLIND_LEVELS[self.g.blind_level].1, self.g.pot);
        let fix = self.fixes.ev_basis;
        let override_eq = if fix && !self.tom_visible { None } else { self.tom.last_hero_equity_vs_ranges };
        let from_panel = override_eq.is_some();
        self.ev_badges = [None; 4];
        self.ev_basis_text = Default::default();
        for (k, on) in enabled.iter().enumerate() {
            if !*on {
                continue;
            }
            let eq = match override_eq {
                Some(e) => e,
                None => self.stats(0, false, rng).0,
            };
            let (code, amt) = match k {
                0 => ('f', 0.0),
                1 | 2 => ('c', 0.0),
                _ => ('r', crate::logic::badge_raise_amount(bb as f64, pot as f64)),
            };
            let scale = if fix { 0.0 } else { 1.0 };
            let ev = crate::logic::hero_action_ev_implied(&self.g, 0, bb as f64, code, amt, Some(eq), scale, rng);
            self.ev_badges[k] = Some(ev);
            if fix {
                self.ev_basis_text[k] = self.ev_basis_for(k, eq, from_panel, ev, amt, bb as f64, rng);
            }
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn ev_basis_for(&self, k: usize, eq: f64, from_panel: bool, ev: f64, raise_amt: f64, bb: f64, rng: &mut PyRandom) -> String {
        let hero = &self.g.players[0];
        let pot = self.g.pot as f64;
        let to_call = (self.g.current_bet - hero.bet_in_round).max(0) as f64;
        let src = if from_panel { "equity against the opponents' estimated ranges" } else { "equity against random hands" };
        let (eff, cs, rs) = crate::logic::implied_assumption(&self.g, 0);
        match k {
            0 => "Fold: you put in nothing more and win nothing: $0.".to_string(),
            1 => "Check: free, nothing changes: $0.".to_string(),
            2 => {
                let imp = eff * cs;
                let with = crate::logic::hero_action_ev_implied(&self.g, 0, bb, 'c', 0.0, Some(eq), 1.0, rng);
                format!(
                    "Call EV ${ev:+.1} = {:.0}% ({src}) x ${:.0} pot after you call - ${to_call:.0} to call. Not counted: ${imp:.0} you might win later ({:.0}% of the ${eff:.0} behind); counting it the figure would be ${with:+.1}.",
                    eq * 100.0,
                    pot + to_call,
                    cs * 100.0
                )
            }
            _ => {
                let imp = eff * rs;
                let with = crate::logic::hero_action_ev_implied(&self.g, 0, bb, 'r', raise_amt, Some(eq), 1.0, rng);
                format!(
                    "Raise EV ${ev:+.1}: if everyone folds you win the ${pot:.0} pot now; when called, 70% of the {:.0}% equity ({src}) is counted. Not counted: ${imp:.0} you might win later ({:.0}% of the ${eff:.0} behind); counting it the figure would be ${with:+.1}.",
                    eq * 100.0,
                    rs * 100.0
                )
            }
        }
    }

    pub fn apply_human_action(&mut self, rng: &mut PyRandom, action: char, amount: i64) {
        if !self.waiting_for_human || self.pending != Need::Human {
            return;
        }
        self.waiting_for_human = false;
        self.pending = Need::None;
        if action == 'f' {
            self.enter_spectator_mode(rng);
        }
        self.process_action(0, action, amount, rng);
    }

    pub fn bot_step(&mut self, rng: &mut PyRandom) -> (char, i64) {
        let Need::Bot(seat) = self.pending else { return ('c', 0) };
        let idx = self.g.current_player_idx;
        debug_assert_eq!(seat, idx);
        self.pending = Need::None;
        let piq = self.piq.get_mut(idx).and_then(|b| b.as_mut());
        let (a, amt) = crate::piq_bots::bot_action(&mut self.g, idx, rng, piq);
        self.process_action(idx, a, amt, rng);
        (a, amt)
    }

    pub fn apply_bot_preferences(&mut self) {
        let mut used: Vec<String> = vec![];
        let n = self.g.players.len();
        self.piq.resize(n, None);
        for seat in 0..n {
            self.piq[seat] = None;
            if self.original_info.get(seat).is_some_and(|(_, st)| st == "human") || (self.fixes.pool_keeps_guests && self.network_seats.contains(&seat)) || self.person_seat(seat) {
                used.push(self.g.players[seat].name.clone());
                continue;
            }
            let id = self.bot_preferences.get(seat).cloned().unwrap_or_else(|| "default".into());
            if id == "default" {
                if let Some((n, st)) = self.original_info.get(seat).cloned() {
                    self.g.players[seat].name = disambiguate(&mut used, &n, seat, &self.fixes);
                    self.g.players[seat].style = st;
                }
            } else if id.starts_with("piq_") {
                let base = crate::settings::bot_cute_name(&id).unwrap_or("Engine Bot").to_string();
                self.g.players[seat].name = disambiguate(&mut used, &base, seat, &self.fixes);
                if let (true, Some(kind)) = (self.engine_bots, crate::piq_bots::kind_of(&id)) {
                    let seed = match self.piq_seed {
                        Some(b) => b + seat as u128,
                        None => std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(7, |d| d.as_nanos()) + seat as u128,
                    };
                    self.piq[seat] = Some(crate::piq_bots::PiqBot::new(kind, seat, seed));
                }
            } else if crate::settings::BOT_STYLES.contains(&id.as_str()) {
                self.g.players[seat].style = id.clone();
                let base = crate::settings::bot_cute_name(&id).unwrap_or(&id).to_string();
                self.g.players[seat].name = disambiguate(&mut used, &base, seat, &self.fixes);
            }
        }
    }

    pub fn mark_open_seats(&mut self) {
        for &s in &self.sitting_out {
            if let Some(p) = self.g.players.get_mut(s) {
                p.active = false;
            }
        }
        for &s in &self.open_seats {
            if s < self.g.players.len() && !self.network_seats.contains(&s) {
                let p = &mut self.g.players[s];
                p.active = false;
                p.name = OPEN_SEAT.into();
            }
        }
    }

    pub fn maybe_randomize_bots(&mut self, rng: &mut PyRandom) {
        if !self.randomize_bots_enabled || !self.beat_defaults_unlocked {
            return;
        }
        let mut pool: Vec<&str> = vec!["optimal", "tight", "loose", "aggressive", "tom"];
        if self.engine_bots {
            pool.extend(["piq_basic_equity", "piq_improved_equity", "piq_external_engine"]);
        }
        for seat in 0..self.g.players.len() {
            if self.g.players[seat].style == "human" || (self.fixes.pool_keeps_guests && self.network_seats.contains(&seat)) {
                continue;
            }
            if self.bot_preferences.get(seat).map(String::as_str).unwrap_or("default") != "default" {
                continue;
            }
            let choice = *rng.choice(&pool);
            if seat >= self.bot_preferences.len() {
                self.bot_preferences.resize(seat + 1, "default".into());
            }
            self.bot_preferences[seat] = choice.to_string();
        }
        self.apply_bot_preferences();
    }

    pub fn reset_bots_to_default_lineup(&mut self, lineup: &[(String, String)]) {
        let mut info: Vec<(String, String)> = self.g.players.iter().map(|p| (p.name.clone(), p.style.clone())).collect();
        for (i, (n, st)) in lineup.iter().enumerate() {
            if let Some(x) = info.get_mut(i + 1) {
                *x = (n.clone(), st.clone());
            }
            if self.person_seat(i + 1) {
                continue;
            }
            if let Some(p) = self.g.players.get_mut(i + 1) {
                p.name = n.clone();
                p.style = st.clone();
            }
        }
        self.original_info = info;
        self.bot_preferences = vec!["default".to_string(); self.g.players.len()];
        self.apply_bot_preferences();
    }

    pub fn person_seat(&self, seat: usize) -> bool {
        self.fixes.guest_follow && seat != 0 && (self.network_seats.contains(&seat) || self.local_seats.contains(&seat) || self.open_seats.contains(&seat))
    }

    pub fn apply_table_size(&mut self, n: usize) {
        let n = n.clamp(2, self.g.players.len());
        for p in self.g.players.iter_mut().skip(n) {
            p.stack = 0;
            p.active = false;
            p.hand.clear();
            p.bet_in_round = 0;
            p.total_invested = 0;
        }
    }

    pub fn fold_out(&mut self, seat: usize, rng: &mut PyRandom) -> bool {
        if !self.hand_in_progress || seat >= self.g.players.len() || !self.g.players[seat].active {
            return false;
        }
        if self.pending == Need::Bot(seat) && (self.network_seats.contains(&seat) || self.local_seats.contains(&seat)) {
            return self.apply_network_action(rng, "fold", 0.0);
        }
        let p = &self.g.players[seat];
        let to_call = (self.g.current_bet - p.bet_in_round).max(0);
        self.events.push(Ev::Act { seat, action: 'f', amount: 0, pot: self.g.pot, stack: p.stack, to_call, street: self.g.street_idx });
        let name = p.name.clone();
        self.note_fold_equity(seat);
        self.note_street_action(seat, format!("{name}: Folds"));
        self.g.players[seat].active = false;
        self.log_action(format!("{name}: Folds"), false, rng);
        if self.g.count_active() < 2 {
            self.pending = Need::None;
            self.end_hand(rng);
        }
        true
    }

    pub fn apply_network_action(&mut self, rng: &mut PyRandom, action: &str, amount: f64) -> bool {
        let Need::Bot(seat) = self.pending else { return false };
        if !self.network_seats.contains(&seat) && !self.local_seats.contains(&seat) {
            return false;
        }
        self.pending = Need::None;
        let i = self.g.current_player_idx;
        let name = self.g.players[i].name.clone();
        let act = action.to_lowercase();
        let kind = match act.as_str() {
            "fold" => Some('f'),
            "check" | "call" => Some('c'),
            "bet" | "raise" | "all-in" => Some('r'),
            _ => None,
        };
        if let Some(k) = kind {
            let to_call = (self.g.current_bet - self.g.players[i].bet_in_round).max(0);
            self.events.push(Ev::Act {
                seat: i,
                action: k,
                amount: amount as i64,
                pot: self.g.pot,
                stack: self.g.players[i].stack,
                to_call,
                street: self.g.street_idx,
            });
        }
        match act.as_str() {
            "fold" => {
                self.note_fold_equity(i);
                self.note_street_action(i, format!("{name}: Folds"));
                self.g.players[i].active = false;
                self.log_action(format!("{name}: Folds"), false, rng);
            }
            "check" => {
                self.note_street_action(i, format!("{name}: Checks"));
                self.log_action(format!("{name}: Checks"), false, rng)
            }
            "call" => {
                let p = &mut self.g.players[i];
                let amt = (self.g.current_bet - p.bet_in_round).min(p.stack);
                p.stack -= amt;
                p.bet_in_round += amt;
                p.total_invested += amt;
                self.g.pot += amt;
                self.note_street_action(i, format!("{name}: Calls ${amt}"));
                self.log_action(format!("{name}: Calls ${amt}"), false, rng);
            }
            "bet" | "raise" => {
                let bb_amount = self.g.bb_amount();
                let to_call_now = (self.g.current_bet - self.g.players[i].bet_in_round).max(0);
                let min_raise_above = bb_amount.max(self.g.last_raise_size);
                let min_total = to_call_now + min_raise_above;
                let bet_amount = (amount as i64).max(min_total);
                let p = &mut self.g.players[i];
                let actual = bet_amount.min(p.stack);
                p.stack -= actual;
                p.bet_in_round += actual;
                p.total_invested += actual;
                self.g.pot += actual;
                if p.bet_in_round > self.g.current_bet {
                    let new_raise_size = p.bet_in_round - self.g.current_bet;
                    self.g.current_bet = p.bet_in_round;
                    self.last_raiser = i as i64;
                    self.g.raises_this_round += 1;
                    if new_raise_size >= min_raise_above {
                        self.g.last_raise_size = new_raise_size;
                    }
                    for (j, q) in self.g.players.iter_mut().enumerate() {
                        if j != i {
                            q.actions_this_round = 0;
                        }
                    }
                }
                let verb = if act == "raise" { "Raises to" } else { "Bets" };
                let total = self.g.players[i].bet_in_round;
                self.note_street_action(i, format!("{name}: Raises to ${total}"));
                self.log_action(format!("{name}: {verb} ${actual}"), false, rng);
            }
            "all-in" => {
                let p = &mut self.g.players[i];
                let amt = p.stack;
                p.stack = 0;
                p.bet_in_round += amt;
                p.total_invested += amt;
                self.g.pot += amt;
                if p.bet_in_round > self.g.current_bet {
                    self.g.current_bet = p.bet_in_round;
                    self.last_raiser = i as i64;
                    self.g.raises_this_round += 1;
                    for (j, q) in self.g.players.iter_mut().enumerate() {
                        if j != i {
                            q.actions_this_round = 0;
                        }
                    }
                }
                let total = self.g.players[i].bet_in_round;
                self.note_street_action(i, format!("{name}: All-in ${total}"));
                self.log_action(format!("{name}: All-in ${amt}"), false, rng);
            }
            _ => {}
        }
        self.g.players[i].actions_this_round += 1;
        if self.g.players[i].stack == 0 && act != "fold" {
            self.record_all_in(&name);
        }
        let n = self.g.players.len();
        self.g.current_player_idx = (self.g.current_player_idx + 1) % n;
        if self.g.count_active() < 2 {
            self.end_hand(rng);
        } else {
            let all_acted = self.g.players.iter().filter(|p| p.active && p.stack > 0).all(|p| p.actions_this_round > 0);
            let all_matched = self.g.players.iter().filter(|p| p.active).all(|p| p.bet_in_round == self.g.current_bet);
            self.round_actions += 1;
            if (all_acted && all_matched) || (self.fixes.livelock_cap && self.round_actions > LIVELOCK_ACTIONS) {
                self.end_betting_round(rng);
            } else {
                self.process_next_player(rng);
            }
        }
        true
    }

    pub fn next_card(&mut self, rng: &mut PyRandom) {
        if !self.waiting_for_human || self.pending != Need::NextCard {
            return;
        }
        self.waiting_for_human = false;
        self.pending = Need::None;
        self.events.push(Ev::NextCard);
        for p in &mut self.g.players {
            if p.active {
                p.actions_this_round = p.actions_this_round.max(1);
            }
        }
        self.end_betting_round(rng);
        if self.needs_allin_runout_pause() {
            self.await_next_card();
        }
    }

    fn enter_spectator_mode(&mut self, rng: &mut PyRandom) {
        self.spectating = true;
        self.tom_visible = false;
        if !self.god_mode {
            self.god_mode = true;
        }
        if !self.show_stats {
            self.show_stats = true;
            self.update_stats_display(rng);
        }
        self.spectator_record_snapshot(rng);
    }

    fn ranges_at_decision(&self, seat: usize, adaptive: bool) -> DecisionRanges {
        let street = if self.g.street_idx < STREETS.len() { STREETS[self.g.street_idx] } else { "River" };
        let bb = BLIND_LEVELS[self.g.blind_level].1;
        let players: Vec<PlayerIn> = self
            .g
            .players
            .iter()
            .enumerate()
            .map(|(k, p)| PlayerIn {
                name: p.name.clone(),
                style: if k == seat { "human".into() } else if p.style == "human" { "optimal".into() } else { p.style.clone() },
                active: p.active,
                stack: p.stack,
                total_invested: p.total_invested,
                hand: p.hand.iter().map(|c| c.to_string()).collect(),
            })
            .collect();
        let board: Vec<String> = self.g.board.iter().map(|c| c.to_string()).collect();
        let hero_hand: Vec<String> = self.g.players[seat].hand.iter().map(|c| c.to_string()).collect();
        let inp = UpdateIn {
            players: &players,
            street,
            board: &board,
            hero_hand: &hero_hand,
            action_history: &self.action_history,
            pot: Some(self.g.pot),
            current_bet: self.g.current_bet,
            hero_bet: self.g.players[seat].bet_in_round,
            hero_position: self.hero_position(),
            bb_amount: bb,
            street_actions: Some(&self.street_actions),
            window: if adaptive { Some(&self.ctx) } else { None },
        };
        let mut tom = self.tom.clone();
        tom.use_visible_cards_only = true;
        tom.raise_level_fix = self.fixes.tom_raise_level;
        tom.adapt_fix = self.fixes.tom_adapt && adaptive;
        tom.pane_fix = self.fixes.tom_pane;
        tom.advice_ev_fix = self.fixes.advice_ev;
        tom.ev_scale = if self.fixes.ev_basis { 0.0 } else { 1.0 };
        let mut rng = PyRandom::new((self.g.hand_number as u128) * 1000 + self.events.len() as u128);
        let out = tom.update_analysis(&inp, &mut rng);
        let ranges: Vec<RangeNote> = out
            .tabs
            .iter()
            .filter(|t| players.iter().any(|p| p.name == t.name && p.active && p.name != players[seat].name))
            .map(|t| RangeNote {
                name: t.name.clone(),
                notation: t.notation.clone(),
                action: t.explanation.lines().find_map(|l| l.strip_prefix("Action: ")).unwrap_or("").trim().to_string(),
                combos: crate::tom::expand_range_to_combos(&t.range, 0.3).len(),
                map: t.range.clone(),
            })
            .collect();
        let maps: Vec<crate::tom::Range> = ranges.iter().map(|r: &RangeNote| r.map.clone()).collect();
        let equity = if maps.is_empty() {
            tom.last_hero_equity_vs_ranges
        } else {
            let board_c: Vec<Card> = self.g.board.clone();
            Some(crate::tom::equity_vs_maps(&self.g.players[seat].hand, &maps, &board_c, 1500, &mut rng))
        };
        DecisionRanges { event: self.events.len(), seat, equity, ranges }
    }

    pub fn exit_spectator_mode(&mut self) {
        let was = self.spectating;
        self.spectating = false;
        if was {
            self.god_mode = false;
            self.show_stats = false;
        }
    }

    fn process_action(&mut self, i: usize, action: char, amount: i64, rng: &mut PyRandom) {
        let to_call = self.g.current_bet - self.g.players[i].bet_in_round;
        if self.g.players[i].style == "human" && self.g.players[i].hand.len() >= 2 {
            let d = self.ranges_at_decision(i, true);
            self.decision_ranges.push(d);
        }
        self.events.push(Ev::Act {
            seat: i,
            action,
            amount,
            pot: self.g.pot,
            stack: self.g.players[i].stack,
            to_call: to_call.max(0),
            street: self.g.street_idx,
        });
        let name = self.g.players[i].name.clone();
        self.track_action(i, action, amount, to_call);
        if action == 'f' {
            self.note_fold_equity(i);
            self.g.players[i].active = false;
            self.log_action(format!("{name}: Folds"), false, rng);
        } else if action == 'r' {
            if self.g.raises_this_round >= 4 {
                let p = &mut self.g.players[i];
                let amt = p.stack.min(to_call);
                p.stack -= amt;
                p.bet_in_round += amt;
                p.total_invested += amt;
                self.g.pot += amt;
                self.log_action(format!("{name}: Calls ${amt} (cap)"), false, rng);
            } else {
                let bb_amount = self.g.bb_amount();
                let min_raise_above = bb_amount.max(self.g.last_raise_size);
                let min_total = to_call + min_raise_above;
                let mut actual_raise = amount.max(min_total);
                let p = &mut self.g.players[i];
                if p.stack <= actual_raise {
                    actual_raise = p.stack;
                }
                p.stack -= actual_raise;
                p.bet_in_round += actual_raise;
                p.total_invested += actual_raise;
                let new_raise_size = (p.bet_in_round - self.g.current_bet).max(0);
                let bet = p.bet_in_round;
                if self.fixes.short_allin_keeps_bet {
                    let raised = bet > self.g.current_bet;
                    self.g.current_bet = self.g.current_bet.max(bet);
                    self.g.pot += actual_raise;
                    if raised {
                        self.log_action(format!("{name}: Raises to ${bet}"), false, rng);
                        self.last_raiser = i as i64;
                        self.g.raises_this_round += 1;
                    } else {
                        self.log_action(format!("{name}: All-in ${bet}"), false, rng);
                    }
                } else {
                    self.g.current_bet = bet;
                    self.g.pot += actual_raise;
                    self.log_action(format!("{name}: Raises to ${bet}"), false, rng);
                    self.last_raiser = i as i64;
                    self.g.raises_this_round += 1;
                }
                if new_raise_size >= min_raise_above {
                    self.g.last_raise_size = new_raise_size;
                }
                for (j, q) in self.g.players.iter_mut().enumerate() {
                    if j != i {
                        q.actions_this_round = 0;
                    }
                }
            }
        } else if to_call > 0 {
            let p = &mut self.g.players[i];
            let amt = p.stack.min(to_call);
            p.stack -= amt;
            p.bet_in_round += amt;
            p.total_invested += amt;
            self.g.pot += amt;
            self.log_action(format!("{name}: Calls ${amt}"), false, rng);
        } else {
            self.log_action(format!("{name}: Checks"), false, rng);
        }
        self.g.players[i].actions_this_round += 1;
        if self.g.players[i].stack == 0 && action != 'f' {
            self.record_all_in(&name);
        }
        self.update_stats_display(rng);
        let n = self.g.players.len();
        self.g.current_player_idx = (self.g.current_player_idx + 1) % n;
        if self.g.count_active() < 2 {
            self.end_hand(rng);
        } else {
            let all_acted = self.g.players.iter().filter(|p| p.active && p.stack > 0).all(|p| p.actions_this_round > 0);
            let all_matched = self.g.players.iter().filter(|p| p.active).all(|p| p.bet_in_round == self.g.current_bet);
            self.round_actions += 1;
            if (all_acted && all_matched) || (self.fixes.livelock_cap && self.round_actions > LIVELOCK_ACTIONS) {
                self.end_betting_round(rng);
            } else {
                self.process_next_player(rng);
            }
        }
    }

    fn note_street_action(&mut self, _seat: usize, text: String) {
        if !self.fixes.guest_view {
            return;
        }
        let street = STREETS[self.g.street_idx.min(STREETS.len() - 1)];
        match self.street_actions.iter_mut().find(|(k, _)| k == street) {
            Some((_, v)) => v.push(text),
            None => self.street_actions.push((street.to_string(), vec![text])),
        }
    }

    fn track_action(&mut self, i: usize, action: char, amount: i64, to_call: i64) {
        let street = STREETS[self.g.street_idx];
        let p = &self.g.players[i];
        let name = p.name.clone();
        if street == "Preflop" && !p.hand.is_empty() {
            let key = hand_class(&p.hand.iter().map(|c| c.to_string()).collect::<Vec<_>>());
            let is_check = action == 'c' && to_call <= 0;
            if !is_check {
                self.ctx.history.bump_action(&name, &key, action, street);
            }
        }
        if p.style == "human" && street != "Preflop" {
            if action == 'r' {
                self.ctx.hero_aggressive_acts += 1;
            } else if action == 'c' && to_call > 0 {
                self.ctx.hero_passive_acts += 1;
            }
        }
        let bb_amt = BLIND_LEVELS[self.g.blind_level].1;
        if action == 'r' && bb_amt > 0 {
            push_capped(&mut self.tell_bet_sizes_bb, &name, amount as f64 / bb_amt as f64, 20);
        }
        let verb = if action == 'f' {
            "fold"
        } else if action == 'r' {
            if to_call > 0 { "raise" } else { "bet" }
        } else if to_call > 0 {
            "call"
        } else {
            "check"
        };
        match self.tell_last_action.iter_mut().find(|(n, _)| *n == name) {
            Some((_, v)) => *v = verb.to_string(),
            None => self.tell_last_action.push((name.clone(), verb.to_string())),
        }
        let text = if action == 'f' {
            format!("{name}: Folds")
        } else if action == 'r' {
            format!("{name}: Raises to ${amount}")
        } else if to_call > 0 {
            format!("{name}: Calls ${to_call}")
        } else {
            format!("{name}: Checks")
        };
        match self.street_actions.iter_mut().find(|(k, _)| k == street) {
            Some((_, v)) => v.push(text),
            None => self.street_actions.push((street.to_string(), vec![text])),
        }
    }

    fn finalize_hand_stats(&mut self, winners: &[usize]) {
        let hero_name = self.g.players[0].name.clone();
        let winner_names: Vec<String> = winners.iter().map(|&w| self.g.players[w].name.clone()).collect();
        {
            let board: Vec<Card> = self.g.board.clone();
            let seats: Vec<(String, bool, bool, Vec<Card>)> = self
                .g
                .players
                .iter()
                .filter(|p| p.style != "human" && !p.hand.is_empty())
                .map(|p| (p.name.clone(), p.active, true, p.hand.clone()))
                .collect();
            for (name, active, _, hand) in seats {
                let prefix = format!("{name}:");
                let aggressive = self.action_history.iter().any(|a| {
                    a.starts_with(prefix.as_str()) && {
                        let l = a.to_lowercase();
                        l.contains("raises") || l.contains("bets")
                    }
                });
                let weak = if self.at_showdown && active && aggressive { showdown_is_weak(&hand, &board) } else { None };
                let st = self.ctx.adapt_stat(&name);
                st.hands += 1;
                if aggressive {
                    st.aggr_hands += 1;
                }
                if let Some(w) = weak {
                    st.shown_aggr += 1;
                    if w {
                        st.shown_bluff += 1;
                    } else {
                        st.shown_strong += 1;
                    }
                }
            }
        }
        if let Some(eq) = self.hero_entry_equity {
            if self.ctx.history.hand_vpip_seen.iter().any(|n| *n == hero_name) {
                let realized = if winner_names.contains(&hero_name) { 1.0 } else { 0.0 };
                self.ctx.hero_realized_sum += realized;
                self.ctx.hero_raw_equity_sum += eq;
                self.ctx.hero_equity_n += 1;
            }
        }
        self.hero_entry_equity = None;
        for n in &winner_names {
            self.table_stat(n).hands_won += 1;
        }
        if self.at_showdown {
            let shown: Vec<String> = self.g.players.iter().filter(|p| p.active).map(|p| p.name.clone()).collect();
            for n in &shown {
                let won = winner_names.contains(n);
                let ts = self.table_stat(n);
                ts.showdowns_seen += 1;
                if won {
                    ts.showdowns_won += 1;
                }
            }
        }
        if let (Some(cls), Some(start)) = (self.cur_hero_class.take(), self.cur_hero_start.take()) {
            let delta = self.g.players[0].stack - start;
            let st = self.hole_stat(&cls);
            st.hands_played += 1;
            if delta >= 0 {
                st.cash_gained += delta;
                if delta > 0 {
                    st.hands_won += 1;
                }
            } else {
                st.cash_lost += -delta;
                st.hands_lost += 1;
            }
            st.net_cash = st.cash_gained - st.cash_lost;
        }
        if self.at_showdown {
            for p in self.g.players.iter().filter(|p| p.active) {
                if !p.hand.is_empty() {
                    let key = hand_class(&p.hand.iter().map(|c| c.to_string()).collect::<Vec<_>>());
                    match self.tell_shown.iter_mut().find(|(n, _)| *n == p.name) {
                        Some((_, v)) => {
                            v.push(key);
                            if v.len() > 12 {
                                v.remove(0);
                            }
                        }
                        None => self.tell_shown.push((p.name.clone(), vec![key])),
                    }
                }
            }
        }
        for (i, p) in self.g.players.iter().enumerate() {
            if p.hand.is_empty() {
                continue;
            }
            let key = hand_class(&p.hand.iter().map(|c| c.to_string()).collect::<Vec<_>>());
            let start = self.starting_169.get(i).copied().unwrap_or(p.stack);
            let delta = p.stack - start;
            let won = winner_names.contains(&p.name);
            self.ctx.history.bump_outcome(&p.name, &key, delta, won);
        }
    }

    fn end_betting_round(&mut self, rng: &mut PyRandom) {
        self.events.push(Ev::StreetEnd { street: self.g.street_idx, pot: self.g.pot });
        self.street_end_msgs.push((self.g.street_idx, self.messages.len()));
        self.capture_street_stats(rng);
        self.spectator_record_snapshot(rng);
        for p in &mut self.g.players {
            p.bet_in_round = 0;
        }
        self.g.current_bet = 0;
        self.g.street_idx += 1;
        if self.g.count_active() < 2 || self.g.street_idx >= STREETS.len() {
            self.end_hand(rng);
            return;
        }
        let street = STREETS[self.g.street_idx];
        let k = if street == "Flop" { 3 } else { 1 };
        let cards = self.g.deck.deal(k);
        self.g.board.extend(cards);
        set_entry(&mut self.board_by_street, street, self.g.board.clone());
        self.log_action(format!("--- {street} ---"), true, rng);
        let l = format!("Board: {}", Self::cards_text(&self.g.board));
        self.wl(&l);
        self.spectator_record_snapshot(rng);
        let mut humans = vec![0usize];
        humans.extend(self.network_seats.iter().chain(self.local_seats.iter()).copied().filter(|&s| s != 0));
        let mut eqs: Vec<(String, f64)> = vec![];
        for seat in humans {
            if seat < self.g.players.len() && self.g.players[seat].active && !self.g.players[seat].hand.is_empty() {
                let eq = self.stats(seat, true, rng).0;
                eqs.push((self.g.players[seat].name.clone(), eq));
            }
        }
        set_entry(&mut self.street_equities, street, eqs);
        self.update_stats_display(rng);
        let n = self.g.players.len();
        self.g.current_player_idx = (self.g.dealer_idx + 1) % n;
        self.betting_round_init(rng);
    }

    pub fn winner_message(&self) -> String {
        let msgs: Vec<String> = self.winner_nets.iter().map(|(n, net)| format!("{n} (${net})")).collect();
        let contested: Vec<&PotResult> = self.last_pot_breakdown.iter().filter(|p| !p.uncalled).collect();
        let tag = if contested.len() > 1 {
            let parts: Vec<String> =
                contested.iter().map(|p| format!("{} ${}->{}", p.label, p.amount, p.winners.join("/"))).collect();
            format!(" | {}", parts.join(", "))
        } else {
            String::new()
        };
        format!("Winner: {}{tag}", msgs.join(", "))
    }

    fn end_hand(&mut self, rng: &mut PyRandom) {
        self.waiting_for_human = false;
        self.hand_in_progress = false;
        if self.g.street_idx < STREETS.len() {
            self.capture_street_stats(rng);
        }
        let n = self.g.players.len();
        let active: Vec<usize> = (0..n).filter(|&i| self.g.players[i].active).collect();
        let side_pots = build_side_pots(&self.g.players);
        self.last_pot_breakdown.clear();
        let mut total_won = vec![0i64; n];
        let mut winners: Vec<usize> = vec![];
        if active.len() == 1 {
            let w = active[0];
            for pot in &side_pots {
                if pot.amount == 0 {
                    continue;
                }
                self.g.players[w].stack += pot.amount;
                total_won[w] += pot.amount;
                self.last_pot_breakdown.push(PotResult {
                    label: pot.label.clone(),
                    amount: pot.amount,
                    winners: vec![self.g.players[w].name.clone()],
                    uncalled: false,
                });
            }
            winners.push(w);
            let net = total_won[w] - self.g.players[w].total_invested;
            let name = self.g.players[w].name.clone();
            self.log_action(format!("{name} wins ${net}!"), false, rng);
            self.wl(&format!("Winner: {name} - ${net} (others folded)"));
            let rows: Vec<String> = self.last_pot_breakdown.iter().map(|p| format!("  {}: ${} -> {name}", p.label, p.amount)).collect();
            for r in rows {
                self.wl(&r);
            }
        } else {
            self.at_showdown = true;
            while self.g.board.len() < 5 {
                let c = self.g.deck.deal(1);
                self.g.board.extend(c);
            }
            let mut ranks = vec![0u32; n];
            let mut results: Vec<String> = vec![];
            for &i in &active {
                let mut cs = self.g.players[i].hand.clone();
                cs.extend(self.g.board.iter().copied());
                let r = evaluate(&cs);
                ranks[i] = r;
                results.push(format!("{}: {}", self.g.players[i].name, handtype(r)));
            }
            for r in results {
                self.log_action(r, false, rng);
            }
            for (pi, pot) in side_pots.iter().enumerate() {
                let amount = pot.amount;
                if amount <= 0 {
                    continue;
                }
                if pot.eligible.is_empty() {
                    let prev = if pi > 0 { side_pots[pi - 1].cap_level } else { 0 };
                    let mut refunds: Vec<String> = vec![];
                    for j in 0..n {
                        let ti = self.g.players[j].total_invested;
                        let share = ti.min(pot.cap_level) - ti.min(prev);
                        if share > 0 {
                            self.g.players[j].stack += share;
                            total_won[j] += share;
                            refunds.push(self.g.players[j].name.clone());
                        }
                    }
                    let l = format!("  {}: ${} refunded to {} (no active claimant)", pot.label, amount, refunds.join(", "));
                    self.wl(&l);
                    self.last_pot_breakdown.push(PotResult {
                        label: pot.label.clone(),
                        amount,
                        winners: refunds,
                        uncalled: true,
                    });
                    continue;
                }
                if pot.eligible.len() == 1 {
                    let sole = pot.eligible[0];
                    let ti = self.g.players[sole].total_invested;
                    let sole_share = ti.min(pot.cap_level) - ti.min(pot.floor_level);
                    self.g.players[sole].stack += amount;
                    total_won[sole] += amount;
                    if sole_share != amount && !winners.contains(&sole) {
                        winners.push(sole);
                    }
                    let sname = self.g.players[sole].name.clone();
                    if sole_share == amount {
                        self.wl(&format!("  {}: ${amount} returned to {sname} (uncalled)", pot.label));
                    } else {
                        self.wl(&format!("  {}: ${amount} -> {sname} (uncontested)", pot.label));
                    }
                    self.last_pot_breakdown.push(PotResult {
                        label: pot.label.clone(),
                        amount,
                        winners: vec![self.g.players[sole].name.clone()],
                        uncalled: sole_share == amount,
                    });
                    continue;
                }
                let best = pot.eligible.iter().map(|&i| ranks[i]).max().unwrap();
                let pot_winners: Vec<usize> = pot.eligible.iter().copied().filter(|&i| ranks[i] == best).collect();
                let cnt = pot_winners.len() as i64;
                let share = amount.div_euclid(cnt);
                let remainder = amount - share * cnt;
                for (k, &w) in pot_winners.iter().enumerate() {
                    let got = share + if k == 0 { remainder } else { 0 };
                    self.g.players[w].stack += got;
                    total_won[w] += got;
                    if !winners.contains(&w) {
                        winners.push(w);
                    }
                }
                let names: Vec<String> = pot_winners.iter().map(|&w| self.g.players[w].name.clone()).collect();
                self.wl(&format!("  {}: ${amount} -> {}", pot.label, names.join(", ")));
                self.last_pot_breakdown.push(PotResult {
                    label: pot.label.clone(),
                    amount,
                    winners: names,
                    uncalled: false,
                });
            }
        }
        self.winner_nets = winners
            .iter()
            .map(|&w| (self.g.players[w].name.clone(), total_won[w] - self.g.players[w].total_invested))
            .collect();
        if active.len() > 1 && !winners.is_empty() {
            let msgs: Vec<String> = self.winner_nets.iter().map(|(n, net)| format!("{n} (${net})")).collect();
            self.wl(&format!("WINNER: {}!", msgs.join(", ")));
        }
        self.wl("Final Stacks:");
        for i in 0..n {
            let l = format!("  {}: ${}", self.g.players[i].name, self.g.players[i].stack);
            self.wl(&l);
        }
        if self.log_on {
            self.wl("Hand Results (Gain/Loss):");
            for i in 0..n {
                let p = &self.g.players[i];
                let start = self.g.starting_stacks.get(i).copied().unwrap_or(p.stack);
                let change = p.stack - start;
                let l = if change > 0 {
                    format!("  {}: +${change}", p.name)
                } else if change < 0 {
                    format!("  {}: -${}", p.name, -change)
                } else {
                    format!("  {}: $0 (broke even)", p.name)
                };
                self.wl(&l);
            }
        }
        self.finalize_hand_stats(&winners);
        self.log_chip_count();
        self.log_table_stats();
        self.log_range_accuracy();
        if self.log_on {
            let lines = crate::hand_text::hand_interpretation_lines_now(self);
            self.wl(&format!("\n{}", "=".repeat(40)));
            self.wl("HAND INTERPRETATION:");
            for line in &lines {
                self.wl(&format!("  {line}"));
            }
            let mut banner: Vec<(String, Vec<String>)> = self.assists_with_moments();
            banner.sort_by(|a, b| a.0.cmp(&b.0));
            for (who, set) in banner {
                let mut v = set.clone();
                v.sort();
                v.dedup();
                self.wl(&format!("  [{who} used while still in hand: {}]", v.join(", ")));
            }
            self.wl(&"=".repeat(40));
        }
        if let Some(&start) = self.g.starting_stacks.first() {
            self.session.record_hand_result(Num::I(self.g.players[0].stack - start));
        }
        self.spectator_record_snapshot(rng);
        self.g.dealer_idx = (self.g.dealer_idx + 1) % n;
        let mut attempts = 0;
        while self.g.players[self.g.dealer_idx].stack <= 0 && attempts < n {
            self.g.dealer_idx = (self.g.dealer_idx + 1) % n;
            attempts += 1;
        }
        self.pending = Need::HandOver;
        let with_chips: Vec<usize> = (0..n).filter(|&i| self.g.players[i].stack > 0).collect();
        if with_chips.len() == 1 {
            let w = with_chips[0];
            if w == 0 {
                self.beat_defaults_unlocked = true;
            }
            self.game_over = Some(w);
        }
    }
}

#[cfg(test)]
mod short_allin_tests {
    use super::*;

    fn short_allin(fixes: Fixes) -> (i64, i64, String) {
        let mut w = Window::new(vec![Player::new("Hero", "human"), Player::new("Short", "tight"), Player::new("Big", "loose")]);
        w.fixes = fixes;
        w.g.current_bet = 100;
        w.g.players[2].bet_in_round = 100;
        w.g.players[1].stack = 30;
        w.g.players[1].bet_in_round = 0;
        let before = w.g.raises_this_round;
        let mut rng = PyRandom::new(1);
        w.process_action(1, 'r', 300, &mut rng);
        (w.g.current_bet, w.g.raises_this_round - before, w.messages.last().cloned().unwrap_or_default())
    }

    #[test]
    fn short_allin_old_and_new() {
        assert_eq!(short_allin(Fixes::default()), (100, 0, "Short: All-in $30".to_string()));
        let (bet, raises, line) = short_allin(Fixes::python());
        assert_eq!((bet, raises), (30, 1), "the old window lowers the bet");
        assert_eq!(line, "Short: Raises to $30");
    }
}
