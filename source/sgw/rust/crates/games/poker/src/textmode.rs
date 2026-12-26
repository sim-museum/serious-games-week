// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use crate::bots::{calculate_current_stats, make_random_bot_lineup, real_bot};
use crate::game::{Game, Player, Quit, Ui, BLIND_LEVELS, HANDS_PER_BLIND_LEVEL, STREETS};
use crate::rng::PyRandom;
use std::io::{BufRead, Write};
use std::path::{Path, PathBuf};

pub fn py_isspace(c: char) -> bool {
    c.is_whitespace() || ('\x1c'..='\x1f').contains(&c)
}
pub fn py_strip(s: &str) -> &str {
    s.trim_matches(py_isspace)
}
pub fn py_split(s: &str) -> Vec<&str> {
    s.split(py_isspace).filter(|x| !x.is_empty()).collect()
}
pub fn py_int(s: &str) -> Option<i128> {
    let t = py_strip(s);
    let (neg, digits) = match t.as_bytes().first() {
        Some(b'+') => (false, &t[1..]),
        Some(b'-') => (true, &t[1..]),
        _ => (false, t),
    };
    if digits.is_empty() || digits.starts_with('_') || digits.ends_with('_') || digits.contains("__") {
        return None;
    }
    let mut v: i128 = 0;
    for ch in digits.chars() {
        if ch == '_' {
            continue;
        }
        let d = ch.to_digit(10)? as i128;
        v = v.saturating_mul(10).saturating_add(d);
    }
    Some(if neg { -v } else { v })
}

fn center(s: &str, w: usize) -> String {
    let n = s.chars().count();
    if n >= w {
        return s.to_string();
    }
    let pad = w - n;
    let left = pad / 2;
    format!("{}{}{}", " ".repeat(left), s, " ".repeat(pad - left))
}

#[repr(C)]
struct Tm {
    tm_sec: i32,
    tm_min: i32,
    tm_hour: i32,
    tm_mday: i32,
    tm_mon: i32,
    tm_year: i32,
    tm_wday: i32,
    tm_yday: i32,
    tm_isdst: i32,
    tm_gmtoff: i64,
    tm_zone: *const u8,
}

#[cfg(unix)]
unsafe extern "C" {
    fn localtime_r(t: *const i64, out: *mut Tm) -> *mut Tm;
}

static PINNED_NOW: std::sync::Mutex<Option<[i32; 6]>> = std::sync::Mutex::new(None);

pub fn pin_now(t: Option<[i32; 6]>) {
    *PINNED_NOW.lock().unwrap() = t;
}

pub fn now_parts() -> [i32; 6] {
    if let Some(t) = *PINNED_NOW.lock().unwrap() {
        return t;
    }
    if let Ok(v) = std::env::var("POKERIQ_FAKE_NOW") {
        let d: Vec<i32> = v.chars().filter(|c| c.is_ascii_digit()).map(|c| c as i32 - 48).collect();
        if d.len() == 14 {
            let n = |a: usize, b: usize| d[a..b].iter().fold(0, |x, y| x * 10 + y);
            return [n(0, 4), n(4, 6), n(6, 8), n(8, 10), n(10, 12), n(12, 14)];
        }
    }
    let secs = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs() as i64)
        .unwrap_or(0);
    #[cfg(unix)]
    {
        let mut tm = Tm {
            tm_sec: 0,
            tm_min: 0,
            tm_hour: 0,
            tm_mday: 0,
            tm_mon: 0,
            tm_year: 0,
            tm_wday: 0,
            tm_yday: 0,
            tm_isdst: 0,
            tm_gmtoff: 0,
            tm_zone: std::ptr::null(),
        };
        let r = unsafe { localtime_r(&secs, &mut tm) };
        if !r.is_null() {
            return [tm.tm_year + 1900, tm.tm_mon + 1, tm.tm_mday, tm.tm_hour, tm.tm_min, tm.tm_sec];
        }
    }
    let days = secs.div_euclid(86400);
    let rem = secs.rem_euclid(86400);
    let z = days + 719468;
    let era = z.div_euclid(146097);
    let doe = z - era * 146097;
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let y = yoe + era * 400 + if m <= 2 { 1 } else { 0 };
    [y as i32, m as i32, d as i32, (rem / 3600) as i32, (rem % 3600 / 60) as i32, (rem % 60) as i32]
}

pub fn hms() -> String {
    let t = now_parts();
    format!("{:02}:{:02}:{:02}", t[3], t[4], t[5])
}
pub fn log_file_name() -> String {
    let t = now_parts();
    format!("poker_log_{:04}{:02}{:02}_{:02}{:02}{:02}.txt", t[0], t[1], t[2], t[3], t[4], t[5])
}

pub fn abspath(p: &Path) -> String {
    let full = if p.is_absolute() { p.to_path_buf() } else { std::env::current_dir().unwrap_or_default().join(p) };
    let mut parts: Vec<String> = vec![];
    for c in full.components() {
        use std::path::Component::*;
        match c {
            CurDir => {}
            ParentDir => {
                parts.pop();
            }
            Normal(s) => parts.push(s.to_string_lossy().into_owned()),
            _ => {}
        }
    }
    format!("/{}", parts.join("/"))
}

fn style_ranges(style: &str) -> Option<[&'static str; 3]> {
    Some(match style {
        "tight" => ["TT+, AQs+, AKo", "77+, ATs+, KQs, AJo+", "Top pair+, strong draws"],
        "loose" => [
            "22+, Axs, Kxs, QTs+, JTs, T9s, 98s, A2o+, K9o+, QTo+",
            "Any pair, any suited, any connector, any broadway",
            "Any pair, any draw, sometimes nothing",
        ],
        "aggressive" => [
            "55+, A2s+, K9s+, QTs+, JTs, T9s, A9o+, KTo+, QJo",
            "22+, suited connectors, broadways",
            "Wide - pairs, draws, air",
        ],
        "optimal" => [
            "77+, A2s+, KTs+, QJs, ATo+, KQo",
            "55+, suited connectors, suited aces",
            "Balanced - value and bluffs",
        ],
        "shark" => [
            "66+, A9s+, KTs+, QJs, AJo+, KQo",
            "22+, suited broadways, suited connectors",
            "Value-heavy, well-sized; few pure bluffs",
        ],
        "station" => ["Rarely raises", "Almost anything", "Calls down with any piece"],
        "tom" => ["Adapts to table", "Adapts to opponent", "Exploitative"],
        _ => return None,
    })
}

fn style_desc(style: &str) -> &str {
    match style {
        "human" => "You",
        "optimal" => "GTO-based play",
        "tight" => "Only plays premium hands",
        "loose" => "Plays many hands",
        "station" => "Calls almost anything",
        "aggressive" => "Bets and raises frequently",
        "shark" => "Solid, well-sized value betting",
        "exploit" => "Adjusts to the other players",
        "icm" => "Plays for survival near the bubble",
        "tom" => "Adapts to opponents",
        other => other,
    }
}

pub struct TextIo<R: BufRead, W: Write> {
    pub god: bool,
    pub tells: bool,
    pub tom: bool,
    pub input: R,
    pub out: W,
    pub log_path: PathBuf,
    pub clear: bool,
}

pub struct TextMode<R: BufRead, W: Write> {
    pub game: Game,
    pub io: TextIo<R, W>,
    pub rng: PyRandom,
}

impl<R: BufRead, W: Write> TextMode<R, W> {
    pub fn new(seed: u128, god: bool, tells: bool, tom: bool, input: R, out: W, log_dir: &Path, clear: bool) -> Self {
        let mut rng = PyRandom::new(seed);
        let mut players = vec![Player::new("Hero (You)", "human")];
        for (n, s) in make_random_bot_lineup(&mut rng) {
            players.push(Player::new(n, s));
        }
        let mut game = Game::new(players);
        game.sb_idx = usize::MAX;
        game.bb_idx = usize::MAX;
        game.include_stats = true;
        game.clock = Some(hms);
        let log_path = log_dir.join(log_file_name());
        TextMode { game, io: TextIo { god, tells, tom, input, out, log_path, clear }, rng }
    }

    pub fn run(&mut self) {
        let _ = self.run_inner();
        let _ = writeln!(self.io.out, "\nThanks for playing PokerIQ!");
        if self.io.log_path.exists() {
            let _ = writeln!(self.io.out, "Session log: {}", abspath(&self.io.log_path));
        }
        let _ = self.io.out.flush();
    }

    fn run_inner(&mut self) -> Result<(), Quit> {
        self.io.show_welcome(&self.game)?;
        loop {
            self.io.display_between_hands(&self.game);
            match self.io.get_command() {
                'q' => break,
                'n' => self.game.deal_hand_ui(&mut self.rng, &mut self.io)?,
                'h' => self.io.show_help()?,
                _ => {}
            }
        }
        Ok(())
    }
}

macro_rules! p {
    ($io:expr) => {{ let _ = writeln!($io.out); }};
    ($io:expr, $($a:tt)*) => {{ let _ = writeln!($io.out, $($a)*); }};
}

impl<R: BufRead, W: Write> TextIo<R, W> {
    fn clear_screen(&mut self) {
        if self.clear {
            let _ = self.out.flush();
            let _ = std::process::Command::new("clear").status();
        }
    }

    fn input(&mut self, prompt: &str) -> Result<String, Quit> {
        let _ = write!(self.out, "{prompt}");
        let _ = self.out.flush();
        let mut buf = Vec::new();
        match self.input.read_until(b'\n', &mut buf) {
            Ok(n) if n > 0 => {
                let mut s = String::from_utf8_lossy(&buf).into_owned();
                if s.ends_with('\n') {
                    s.pop();
                }
                Ok(s)
            }
            _ => {
                let _ = writeln!(self.out);
                Err(Quit)
            }
        }
    }

    fn pause(&mut self, msg: &str) -> Result<(), Quit> {
        self.input(&format!("\n  --- {msg} ---")).map(|_| ())
    }

    fn write_log(&mut self, g: &mut Game) {
        if g.log.is_empty() {
            return;
        }
        let mut text = String::new();
        for l in g.log.drain(..) {
            text.push_str(&l);
            if !l.starts_with("  [STATS]\n") {
                text.push('\n');
            }
        }
        if let Ok(mut f) = std::fs::OpenOptions::new().append(true).create(true).open(&self.log_path) {
            let _ = f.write_all(text.as_bytes());
        }
    }

    pub fn show_welcome(&mut self, g: &Game) -> Result<(), Quit> {
        self.clear_screen();
        p!(self, "{}", "=".repeat(70));
        p!(self, "{}", center("POKERIQ - Text Mode", 70));
        p!(self, "{}", "=".repeat(70));
        let mut modes = vec![];
        if self.god {
            modes.push("God Mode");
        }
        if self.tells {
            modes.push("Tells Visible");
        }
        if self.tom {
            modes.push("Theory of Mind");
        }
        if !modes.is_empty() {
            p!(self, "  Active modes: {}", modes.join(", "));
        } else {
            p!(self, "  Standard mode");
        }
        p!(self);
        p!(self, "  A poker training application with AI opponents.");
        p!(self);
        p!(self, "  Players:");
        for pl in &g.players {
            p!(self, "    - {}: {}", pl.name, style_desc(&pl.style));
        }
        p!(self);
        p!(self, "{}", "=".repeat(70));
        self.input("\nPress Enter to start...").map(|_| ())
    }

    pub fn show_help(&mut self) -> Result<(), Quit> {
        self.clear_screen();
        p!(self, "{}", "=".repeat(70));
        p!(self, "{}", center("POKERIQ HELP", 70));
        p!(self, "{}", "=".repeat(70));
        p!(self);
        p!(self, "COMMANDS:");
        p!(self, "  n, new     - Deal a new hand (Enter does the same)");
        p!(self, "  h, help    - Show this help screen");
        p!(self, "  q, quit    - Exit the game");
        p!(self);
        p!(self, "DURING A HAND:");
        p!(self, "  f          - Fold");
        p!(self, "  c          - Call or Check");
        p!(self, "  r          - Raise (you'll be prompted for the total)");
        p!(self, "  r <total>  - Raise to a total bet, e.g. r 20");
        p!(self, "  a          - All-in");
        p!(self, "  q          - Quit");
        p!(self);
        p!(self, "POKER BASICS:");
        p!(self, "  - Blinds increase after every {} hands", HANDS_PER_BLIND_LEVEL);
        p!(self, "  - Best 5-card hand wins at showdown");
        p!(self, "  - Hand rankings: High Card < Pair < Two Pair < Three of a Kind");
        p!(self, "    < Straight < Flush < Full House < Four of a Kind < Straight Flush");
        p!(self);
        if self.god {
            p!(self, "GOD MODE: You can see all opponent cards");
        }
        if self.tom {
            p!(self, "THEORY OF MIND: Shows estimated opponent hand ranges");
        }
        p!(self);
        p!(self, "{}", "=".repeat(70));
        self.input("\nPress Enter to continue...").map(|_| ())
    }

    pub fn display_between_hands(&mut self, g: &Game) {
        self.clear_screen();
        p!(self, "{}", "=".repeat(70));
        let (sb, bb) = BLIND_LEVELS[g.blind_level];
        p!(self, "{}", center("POKERIQ - Text Mode", 70));
        p!(self, "Hand #{}  |  Blinds: ${}/${}", g.hand_number, sb, bb);
        p!(self, "{}", "=".repeat(70));
        p!(self);
        p!(self, "PLAYER STACKS:");
        p!(self, "  {:<20} {:>10}", "Name", "Stack");
        p!(self, "  {}", "-".repeat(32));
        for pl in &g.players {
            let marker = if pl.stack <= 0 { " (BUST)" } else { "" };
            p!(self, "  {:<20} ${:>9}{}", pl.name, pl.stack, marker);
        }
        p!(self);
        p!(self, "{}", "-".repeat(70));
        p!(self, "  Commands: (N)ew hand [Enter]  (H)elp  (Q)uit");
        p!(self, "{}", "-".repeat(70));
    }

    pub fn get_command(&mut self) -> char {
        loop {
            let cmd = match self.input("\n  > ") {
                Ok(s) => py_strip(&s).to_lowercase(),
                Err(Quit) => return 'q',
            };
            match cmd.as_str() {
                "n" | "new" | "" => return 'n',
                "h" | "help" => return 'h',
                "q" | "quit" | "exit" => return 'q',
                _ => {}
            }
            p!(self, "  Unknown command. Type 'h' for help.");
        }
    }

    pub fn display_state(&mut self, g: &Game, rng: &mut PyRandom) {
        self.clear_screen();
        self.display_header(g);
        self.display_board(g);
        self.display_players(g);
        if self.tells || self.god {
            self.display_statistics(g, rng);
        }
        self.display_action_log(g);
        if self.tom {
            self.display_theory_of_mind(g);
        }
        self.display_strategy_advice(g);
    }

    fn display_header(&mut self, g: &Game) {
        let street = if g.street_idx < STREETS.len() { STREETS[g.street_idx] } else { "Showdown" };
        let (sb, bb) = BLIND_LEVELS[g.blind_level];
        p!(self, "{}", "=".repeat(70));
        p!(self, "{}", center("POKERIQ", 70));
        p!(self, "Hand #{}  |  {}  |  Blinds: ${}/${}", g.hand_number, street, sb, bb);
        p!(self, "{}", "=".repeat(70));
    }

    fn format_board(g: &Game) -> String {
        let mut cards: Vec<String> = g.board.iter().map(|c| format!("[{c}]")).collect();
        while cards.len() < 5 {
            cards.push("[  ]".to_string());
        }
        cards.join(" ")
    }

    fn display_board(&mut self, g: &Game) {
        p!(self, "  Board: {}", Self::format_board(g));
        p!(self, "  Pot: ${}", g.pot);
        p!(self, "{}", "-".repeat(70));
    }

    fn position(g: &Game, i: usize) -> &'static str {
        if !g.hand_in_progress && g.street_idx < 4 {
            return "";
        }
        if g.players[i].hand.is_empty() {
            return "";
        }
        let n = g.players.len();
        if i == g.dealer_idx {
            return "BT";
        }
        if i == g.sb_idx {
            return "SB";
        }
        if i == g.bb_idx {
            return "BB";
        }
        let mut utg = (g.bb_idx + 1) % n;
        while g.players[utg].hand.is_empty() && utg != g.bb_idx {
            utg = (utg + 1) % n;
        }
        if i == utg {
            return "UTG";
        }
        let mut co = (g.dealer_idx + n - 1) % n;
        while g.players[co].hand.is_empty() && co != g.dealer_idx {
            co = (co + n - 1) % n;
        }
        if i == co {
            return "CO";
        }
        "MP"
    }

    fn display_players(&mut self, g: &Game) {
        p!(self, "  PLAYERS:");
        p!(self, "  {:<4} {:<18} {:>8} {:>6}  {:<12} Status", "Pos", "Name", "Stack", "Bet", "Cards");
        p!(self, "  {}", "-".repeat(64));
        for (i, pl) in g.players.iter().enumerate() {
            let pos = Self::position(g, i);
            let cards = if !pl.hand.is_empty() {
                if pl.style == "human" || self.god || (g.street_idx >= 4 && pl.active) {
                    format!("[{}] [{}]", pl.hand[0], pl.hand[1])
                } else {
                    "[??] [??]".to_string()
                }
            } else if pl.stack > 0 {
                "[--] [--]".to_string()
            } else {
                "(out)".to_string()
            };
            let status = if !pl.active {
                "Folded"
            } else if i == g.current_player_idx && pl.style == "human" {
                "<< YOUR TURN"
            } else if pl.stack <= 0 && !pl.hand.is_empty() {
                "All-in"
            } else {
                ""
            };
            let stack = format!("${:>7}", pl.stack);
            let bet = format!("${:>4}", pl.bet_in_round);
            p!(self, "  {:<4} {:<18} {} {}  {:<12} {}", pos, pl.name, stack, bet, cards, status);
        }
        p!(self, "{}", "-".repeat(70));
    }

    fn display_statistics(&mut self, g: &Game, rng: &mut PyRandom) {
        let hero = &g.players[0];
        if hero.hand.is_empty() || !hero.active {
            return;
        }
        let (equity, pot_odds, to_call) = calculate_current_stats(g, 0, self.god, rng);
        let opps: Vec<&Player> = g.players.iter().enumerate().filter(|(j, q)| *j != 0 && q.active).map(|(_, q)| q).collect();
        let implied = if !opps.is_empty() && to_call > 0 {
            let sum: i64 = opps.iter().map(|q| q.stack).sum();
            (sum as f64 / opps.len() as f64) / to_call as f64
        } else {
            0.0
        };
        p!(self, "  STATISTICS:");
        p!(self, "  Your Equity: {:.1}%   |   Pot Odds: {:.1}%   |   To Call: ${}", equity * 100.0, pot_odds * 100.0, to_call);
        if implied > 0.0 {
            p!(self, "  Implied Odds: {:.1}:1", implied);
        }
        if pot_odds > 0.0 {
            if equity > pot_odds {
                p!(self, "  >>> POSITIVE EV - Equity beats pot odds <<<");
            } else {
                p!(self, "  >>> NEGATIVE EV - Pot odds exceed equity <<<");
            }
        }
        p!(self, "{}", "-".repeat(70));
    }

    fn display_action_log(&mut self, g: &Game) {
        if !g.action_log.is_empty() {
            p!(self, "  RECENT ACTIONS:");
            let start = g.action_log.len().saturating_sub(6);
            for a in &g.action_log[start..] {
                p!(self, "    {}", a);
            }
            p!(self, "{}", "-".repeat(70));
        }
    }

    fn display_theory_of_mind(&mut self, g: &Game) {
        p!(self, "  THEORY OF MIND - Opponent Range Estimates:");
        for pl in &g.players {
            if pl.style == "human" || !pl.active {
                continue;
            }
            let ranges = style_ranges(&pl.style);
            let range_str = match ranges {
                Some(r) => {
                    if g.street_idx == 0 {
                        r[0]
                    } else {
                        r[2]
                    }
                }
                None => "Unknown",
            };
            p!(self, "    {}: {}", pl.name, range_str);
        }
        p!(self, "{}", "-".repeat(70));
    }

    fn display_strategy_advice(&mut self, g: &Game) {
        let hero = &g.players[0];
        if hero.hand.is_empty() || !hero.active {
            return;
        }
        p!(self, "  ADVISOR SAYS:");
        let c1 = hero.hand[0].to_string();
        let c2 = hero.hand[1].to_string();
        let b1: Vec<char> = c1.chars().collect();
        let b2: Vec<char> = c2.chars().collect();
        let (r1, r2, s1, s2) = (b1[0], b2[0], b1[1], b2[1]);
        let is_pair = r1 == r2;
        let is_suited = s1 == s2;
        let ranks = "AKQJT98765432";
        let idx = |c: char| ranks.find(c).unwrap() as i64;
        if g.street_idx == 0 {
            p!(self, "    Hand: [{}] [{}]", c1, c2);
            if is_pair {
                let rv = idx(r1);
                if rv <= 2 {
                    p!(self, "    >> PREMIUM PAIR - Raise for value, 3-bet if raised");
                } else if rv <= 5 {
                    p!(self, "    >> MEDIUM PAIR - Raise or call, set mining if deep");
                } else {
                    p!(self, "    >> SMALL PAIR - Set mine with good implied odds (15:1+)");
                }
            } else if "AK".contains(r1) && "AK".contains(r2) {
                p!(self, "    >> BIG SLICK - Premium hand, raise or 3-bet");
            } else if r1 == 'A' || r2 == 'A' {
                if is_suited {
                    p!(self, "    >> SUITED ACE - Good for flush draws, can open wide");
                } else {
                    p!(self, "    >> ACE HIGH - Kicker matters, be careful postflop");
                }
            } else if is_suited && (idx(r1) - idx(r2)).abs() <= 2 {
                p!(self, "    >> SUITED CONNECTOR - Play for straights/flushes");
            } else {
                p!(self, "    >> MARGINAL - Play cautiously or fold to raises");
            }
        } else {
            let board_ranks: Vec<char> = g.board.iter().map(|c| c.to_string().chars().next().unwrap()).collect();
            if is_pair {
                if board_ranks.iter().all(|&br| idx(r1) < idx(br)) {
                    p!(self, "    >> OVERPAIR - Strong, bet for value and protection");
                } else {
                    p!(self, "    >> POCKET PAIR - Underpair, proceed with caution");
                }
            } else if board_ranks.contains(&r1) || board_ranks.contains(&r2) {
                let hit = if board_ranks.contains(&r1) { r1 } else { r2 };
                let mut top = board_ranks[0];
                for &b in &board_ranks {
                    if idx(b) < idx(top) {
                        top = b;
                    }
                }
                if hit == top {
                    p!(self, "    >> TOP PAIR - Bet for value, watch for raises");
                } else {
                    p!(self, "    >> MIDDLE/BOTTOM PAIR - Pot control, check-call");
                }
            } else {
                let suits_on_board: Vec<char> = g.board.iter().map(|c| c.to_string().chars().nth(1).unwrap()).collect();
                let hero_suits = [s1, s2];
                let flush_draw = hero_suits.iter().any(|&s| {
                    suits_on_board.iter().filter(|&&x| x == s).count() + hero_suits.iter().filter(|&&x| x == s).count() >= 4
                });
                if flush_draw {
                    p!(self, "    >> FLUSH DRAW - 9 outs, ~35% by river. Semi-bluff or call");
                } else {
                    p!(self, "    >> MISSED - Check or fold unless you can bluff");
                }
            }
        }
        match Self::position(g, 0) {
            "BT" => p!(self, "    Position: BUTTON - Best position, can play wider"),
            "SB" | "BB" => p!(self, "    Position: BLINDS - Defend appropriately"),
            "UTG" => p!(self, "    Position: UTG - Tightest, only play premium hands"),
            _ => {}
        }
        p!(self, "{}", "-".repeat(70));
    }

    fn get_action(&mut self, g: &Game) -> Result<(char, i64), Quit> {
        let hero = &g.players[0];
        let to_call = (g.current_bet - hero.bet_in_round).max(0);
        let bb = BLIND_LEVELS[g.blind_level].1;
        let min_raise_above = bb.max(g.last_raise_size);
        let min_to = g.current_bet + min_raise_above;
        let max_to = hero.stack + hero.bet_in_round;
        let can_raise = hero.stack > to_call && g.raises_this_round < 4;
        let call_str = if to_call == 0 { "(C)heck".to_string() } else { format!("(C)all ${}", to_call.min(hero.stack)) };
        let raise_str = if !can_raise {
            String::new()
        } else if max_to <= min_to {
            format!("(A)ll-in ${max_to}")
        } else {
            format!("(R)aise to [${min_to}-${max_to}]  (A)ll-in")
        };
        p!(self, "\n  YOUR ACTION:  (F)old  {}  {}  (Q)uit", call_str, raise_str);
        loop {
            let cmd = py_strip(&self.input("  > ")?).to_lowercase();
            let c = cmd.as_str();
            if matches!(c, "q" | "quit" | "exit") {
                return Err(Quit);
            }
            if matches!(c, "f" | "fold") {
                return Ok(('f', 0));
            }
            if matches!(c, "c" | "call" | "check" | "k") {
                return Ok(('c', 0));
            }
            let is_a = matches!(c, "a" | "allin" | "all-in");
            if is_a && can_raise {
                return Ok(('r', hero.stack));
            }
            if c.starts_with('r') && can_raise {
                if max_to <= min_to {
                    return Ok(('r', hero.stack));
                }
                let replaced = c.replace('$', " ");
                let parts = py_split(&replaced);
                let amt_input = if parts.len() > 1 {
                    parts[1].to_string()
                } else {
                    py_strip(&self.input(&format!("  Raise to (${min_to}-${max_to}, 'a' = all-in): "))?).to_lowercase()
                };
                if matches!(amt_input.as_str(), "a" | "allin" | "all-in") {
                    return Ok(('r', hero.stack));
                }
                let Some(total) = py_int(&amt_input) else {
                    p!(self, "  Invalid amount. Use: r <total>, e.g. r 20");
                    continue;
                };
                if (min_to as i128) <= total && total <= (max_to as i128) {
                    return Ok(('r', total as i64 - hero.bet_in_round));
                }
                p!(self, "  Raise to between ${} and ${}", min_to, max_to);
                continue;
            }
            if c.starts_with('r') || is_a {
                p!(self, "  You can't raise now. Call/check or fold.");
                continue;
            }
            p!(self, "  Invalid action. Use F, C, R <total>, A or Q");
        }
    }
}

impl<R: BufRead, W: Write> Ui for TextIo<R, W> {
    fn act(&mut self, g: &mut Game, seat: usize, rng: &mut PyRandom) -> Result<(char, i64), Quit> {
        if g.players[seat].style == "human" {
            self.write_log(g);
            self.display_state(g, rng);
            self.get_action(g)
        } else {
            Ok(real_bot(g, seat, rng))
        }
    }

    fn after_street(&mut self, g: &mut Game, rng: &mut PyRandom) -> Result<(), Quit> {
        self.write_log(g);
        self.display_state(g, rng);
        let street = STREETS[g.street_idx];
        self.pause(&format!("{street} dealt. Press Enter to continue"))
    }

    fn after_hand(&mut self, g: &mut Game, rng: &mut PyRandom) -> Result<(), Quit> {
        self.write_log(g);
        self.display_state(g, rng);
        p!(self, "\n{}", "=".repeat(70));
        p!(self, "{}", center("HAND COMPLETE", 70));
        p!(self, "{}", "=".repeat(70));
        if !g.showdown.is_empty() {
            p!(self, "\n  Final Board: {}", Self::format_board(g));
            p!(self, "\n  SHOWDOWN:");
            p!(self, "{}", g.showdown.join("\n"));
            p!(self);
        }
        p!(self, "{}", g.summary.join("\n"));
        p!(self, "{}", "=".repeat(70));
        self.pause("Press Enter to continue")
    }

    fn game_over(&mut self, g: &mut Game, won: bool) -> Result<(), Quit> {
        if won {
            p!(self, "\n  You've won! All opponents are eliminated!");
        } else {
            p!(self, "\n  You're out of chips!");
        }
        let ans = self.input("  Start a new game? (y/n): ")?;
        if py_strip(&ans).to_lowercase().starts_with('y') {
            g.reset_game();
        }
        Ok(())
    }

    fn flush(&mut self, g: &mut Game) {
        self.write_log(g);
    }
}
