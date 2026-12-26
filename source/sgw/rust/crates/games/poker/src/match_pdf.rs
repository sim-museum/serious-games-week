// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use iq_report::{Chart, ChartKind, Diagram, EquityBar, Meta, PageSize, PokerSeat, PokerTable, Report, Series};

use crate::cards::Card;
use iq_report::pdf::Rgb;
use crate::match_report::{action_text, key_moments, match_stats, street_of, HandRecord, Match, PlayerStats};

const OTHER_COLOURS: [(u8, u8, u8); 8] = [(90, 90, 90), (128, 80, 170), (150, 95, 45), (30, 120, 140), (200, 80, 150), (110, 140, 30), (60, 60, 160), (170, 130, 110)];

#[derive(Clone, Debug, Default)]
pub struct PdfOptions {
    pub page: PageSize,
    pub table: String,
    pub saved: String,
    pub two_colour_cards: bool,
    pub metaphors: Vec<(String, String)>,
}

pub fn card_text(c: &Card) -> String {
    let s = c.to_string();
    let (r, su) = s.split_at(1);
    let r = if r == "T" { "10" } else { r };
    let sym = match su {
        "s" => '\u{2660}',
        "h" => '\u{2665}',
        "d" => '\u{2666}',
        _ => '\u{2663}',
    };
    format!("{r}{sym}")
}

pub fn cards_text(cs: &[Card]) -> String {
    cs.iter().map(card_text).collect::<Vec<_>>().join(" ")
}

fn money(n: i64) -> String {
    format!("{}${}", if n < 0 { "-" } else if n > 0 { "+" } else { "" }, n.abs())
}

fn pct_of(v: Option<f64>) -> String {
    v.map(|v| format!("{v:.0}%")).unwrap_or_else(|| "-".into())
}

fn ratio(a: u32, b: u32) -> String {
    if b == 0 { "-".into() } else { format!("{:.0}% ({a}/{b})", 100.0 * a as f64 / b as f64) }
}

const VIEWER_COLOUR: (u8, u8, u8) = (20, 70, 200);

fn colours(stats: &[PlayerStats], viewer: &str) -> Vec<(u8, u8, u8)> {
    let mut k = 0;
    stats
        .iter()
        .map(|p| {
            p.colour.unwrap_or_else(|| {
                if p.name == viewer {
                    return VIEWER_COLOUR;
                }
                let c = OTHER_COLOURS[k % OTHER_COLOURS.len()];
                k += 1;
                c
            })
        })
        .collect()
}

fn viewer_name(m: &Match) -> String {
    m.hands.last().and_then(|h| h.seats.get(h.viewer)).map(|s| s.name.clone()).unwrap_or_default()
}

pub fn action_lines(h: &HandRecord) -> Vec<String> {
    let mut out = vec![];
    let name = |i: usize| h.seats.get(i).map(|s| s.name.clone()).unwrap_or_default();
    out.push(format!("Preflop: blinds ${}/${} ({} and {}); button {}", h.blinds.0, h.blinds.1, name(h.sb), name(h.bb), name(h.button)));
    for st in 0..4 {
        let acts: Vec<String> = h.actions.iter().filter(|a| a.street == st).map(|a| action_text(h, a)).collect();
        if acts.is_empty() {
            continue;
        }
        let board = match st {
            1 => h.board.get(..3).map(cards_text),
            2 => h.board.get(3..4).map(cards_text),
            3 => h.board.get(4..5).map(cards_text),
            _ => None,
        };
        let head = match board {
            Some(b) => format!("{} {b}", street_of(st)),
            None => street_of(st).to_string(),
        };
        if st == 0 {
            out.push(format!("  {}", acts.join(", ")));
        } else {
            out.push(format!("{head}: {}", acts.join(", ")));
        }
    }
    if h.showdown {
        let shown: Vec<String> = h.seats.iter().filter(|s| s.showdown && !s.cards.is_empty()).map(|s| format!("{} {}", s.name, cards_text(&s.cards))).collect();
        if !shown.is_empty() {
            out.push(format!("Showdown: {}", shown.join(", ")));
        }
    }
    out.push(format!("Result: {}", result_text(h)));
    out
}

pub fn result_text(h: &HandRecord) -> String {
    let won: Vec<String> = h.seats.iter().filter(|s| s.dealt && s.end > s.start).map(|s| format!("{} wins ${}", s.name, s.end - s.start)).collect();
    let w = if won.is_empty() { "no change".to_string() } else { won.join(", ") };
    format!("{w} (pot ${})", h.pot_total)
}

pub fn compact_story(text: &str) -> String {
    let mut paras: Vec<String> = vec![];
    for block in text.split("\n\n") {
        let mut p = String::new();
        for line in block.lines().map(str::trim) {
            let rule = !line.is_empty() && line.chars().all(|c| c == '-' || c == '=');
            if line.is_empty() || rule || (line.starts_with("Hand #") && line.ends_with("Analysis")) {
                continue;
            }
            if !p.is_empty() {
                p.push_str(if p.ends_with(':') { " " } else { "; " });
            }
            p.push_str(line);
        }
        if !p.is_empty() {
            paras.push(p);
        }
    }
    paras.join("\n")
}

pub fn clean_review(text: &str) -> String {
    text.lines().filter(|l| !l.trim_start().starts_with("Analyse hand asks")).collect::<Vec<_>>().join("\n").trim().to_string()
}

pub fn table_diagram(h: &HandRecord) -> PokerTable {
    let winners = h.winners();
    let at_table = |s: &crate::match_report::SeatRec| s.dealt || s.start > 0 || s.end > 0 || s.seat == h.viewer;
    let viewer = h.seats.iter().filter(|s| at_table(s)).position(|s| s.seat == h.viewer).unwrap_or(0);
    let seats = h
        .seats
        .iter()
        .filter(|s| at_table(s))
        .map(|s| {
            let net = s.end - s.start;
            let note = if !s.dealt {
                "not dealt in".to_string()
            } else if winners.contains(&s.name) && net > 0 {
                format!("wins ${net}")
            } else if let Some(st) = s.folded_on {
                format!("folded {}", if st == 0 { "preflop".to_string() } else { format!("on {}", street_of(st).to_lowercase()) })
            } else if s.showdown {
                "showed".to_string()
            } else {
                String::new()
            };
            PokerSeat {
                name: s.name.clone(),
                colour: s.colour,
                stack: format!("${}", s.end),
                change: if s.dealt { net } else { 0 },
                cards: s.cards.iter().map(|c| c.to_string()).collect(),
                dealt: s.dealt,
                folded: s.folded_on.is_some(),
                winner: winners.contains(&s.name) && net > 0,
                button: s.seat == h.button,
                you: s.seat == h.viewer,
                note,
            }
        })
        .collect();
    let (title, equity) = match h.equity.iter().find(|(n, _)| h.seats.get(h.viewer).is_some_and(|s| &s.name == n)).or(h.equity.first()) {
        Some((name, rows)) => (
            format!("{name}: how strong the hand was"),
            rows.iter().map(|r| EquityBar { label: if r.street == "Preflop" { "Pre".into() } else { r.street.clone() }, actual: r.actual, random: r.random, ranges: r.ranges, players: r.players }).collect(),
        ),
        None => (String::new(), vec![]),
    };
    PokerTable {
        seats,
        viewer,
        board: h.board.iter().map(|c| c.to_string()).collect(),
        pot: format!("Pot ${}", h.pot_total),
        actions: action_lines(h),
        equity_title: title,
        equity,
        title: format!("Hand {}  -  blinds ${}/${}", h.number, h.blinds.0, h.blinds.1),
    }
}

pub fn match_report(m: &Match, o: &PdfOptions) -> Report {
    let stats = match_stats(&m.hands);
    let me = viewer_name(m);
    let cols = colours(&stats, &me);
    let blinds: Vec<(i64, i64)> = {
        let mut v: Vec<(i64, i64)> = m.hands.iter().map(|h| h.blinds).collect();
        v.dedup();
        v
    };
    let blinds_text = match (blinds.first(), blinds.last()) {
        (Some(a), Some(b)) if a != b => format!("${}/${} rising to ${}/${}", a.0, a.1, b.0, b.1),
        (Some(a), _) => format!("${}/${}", a.0, a.1),
        _ => "-".into(),
    };
    let players = stats.iter().map(|p| if p.name == me { format!("{} (you)", p.name) } else { p.name.clone() }).collect::<Vec<_>>().join(", ");
    let hands_text = match (m.hands.first(), m.hands.last()) {
        (Some(a), Some(b)) => format!("{} (hands {} to {})", m.hands.len(), a.number, b.number),
        _ => "0".into(),
    };
    let mut meta = Meta::new("Poker match report").page(o.page).creator("Serious Games Week Poker").row("Date", if o.saved.is_empty() || o.saved == m.started { m.started.clone() } else { format!("{} (saved {})", m.started, o.saved) });
    if !o.table.is_empty() {
        meta = meta.row("Table", o.table.clone());
    }
    meta = meta.row("Players", players).row("Blinds", blinds_text).row("Hands", hands_text);
    if let Some(p) = stats.iter().find(|p| p.name == me) {
        meta = meta.row("Your result", format!("{} ({:+.1} big blinds; {} big blinds per 100 hands)", money(p.net), p.net_bb, p.bb_per_100().map(|v| format!("{v:+.1}")).unwrap_or_else(|| "-".into())));
    }
    let ink = |r: u8, g: u8, b: u8| Rgb(r as f64 / 255.0, g as f64 / 255.0, b as f64 / 255.0);
    let (black, red) = (ink(20, 20, 20), ink(220, 20, 60));
    let (diamonds, clubs) = if o.two_colour_cards { (red, black) } else { (ink(30, 80, 200), ink(20, 140, 60)) };
    let mut r = Report::new(meta).suit_colours([black, red, diamonds, clubs]);

    if !o.metaphors.is_empty() {
        r = r.add_heading("The players in one sentence");
        for (_, line) in &o.metaphors {
            r = r.add_text(line.clone());
        }
    }

    if !m.aid_summary.is_empty() {
        r = r.add_heading("Aids used");
        for l in m.aid_summary.iter().chain(m.aid_timeline.iter()) {
            r = r.add_text(l.clone());
        }
    }

    r = r.add_heading("Statistics for the whole match");
    r = r.add_text("How each player played. Hands: the hands dealt to the player. VPIP: the hands in which the player put chips in before the flop of their own free will (a call or a raise; the blinds do not count). PFR: the hands with a raise before the flop. AF (aggression): bets and raises after the flop divided by calls after the flop. 3-bet: how often the player re-raised a single raise before the flop when they could. C-bet: how often the player who raised last before the flop bet the flop when they could. Fold to bet: how often the player folded to a bet or raise after the flop.");
    let style_rows: Vec<Vec<String>> = stats
        .iter()
        .map(|p| {
            vec![
                p.name.clone(),
                p.hands.to_string(),
                pct_of(p.vpip_pct()),
                pct_of(p.pfr_pct()),
                match p.aggression() {
                    None => "-".into(),
                    Some(a) if a.is_infinite() => format!("{} bets, no call", p.post_aggr),
                    Some(a) => format!("{a:.1}"),
                },
                ratio(p.three_bets, p.three_bet_chances),
                ratio(p.cbets, p.cbet_chances),
                ratio(p.folds_to_bets, p.faced_bets),
            ]
        })
        .collect();
    r = r.add_table(["Player", "Hands", "VPIP", "PFR", "AF", "3-bet", "C-bet", "Fold to bet"].map(String::from).to_vec(), style_rows);
    r = r.add_text("The results. WTSD (went to showdown): of the hands in which the player saw the flop, how many went to a showdown with them. W$SD: of those showdowns, how many won chips. Net: chips won or lost; in big blinds, each hand counted at its own blinds; BB/100: big blinds won per 100 hands.");
    let result_rows: Vec<Vec<String>> = stats
        .iter()
        .map(|p| {
            vec![
                p.name.clone(),
                ratio(p.showdowns, p.saw_flop),
                ratio(p.showdowns_won, p.showdowns),
                if p.biggest_pot_won > 0 { format!("${}", p.biggest_pot_won) } else { "-".into() },
                if p.biggest_loss > 0 { format!("${}", p.biggest_loss) } else { "-".into() },
                money(p.net),
                format!("{:+.1}", p.net_bb),
                p.bb_per_100().map(|v| format!("{v:+.1}")).unwrap_or_else(|| "-".into()),
            ]
        })
        .collect();
    r = r.add_table(["Player", "WTSD", "W$SD", "Biggest pot won", "Biggest loss", "Net", "Net BB", "BB/100"].map(String::from).to_vec(), result_rows);
    let numbers: Vec<i64> = m.hands.iter().map(|h| h.number).collect();
    let series: Vec<Series> = stats
        .iter()
        .zip(&cols)
        .map(|(p, c)| {
            let mut v = vec![p.first_stack as f64];
            let mut last = p.first_stack;
            let mut started = false;
            for n in &numbers {
                if let Some((_, s)) = p.stacks.iter().find(|(h, _)| h == n) {
                    last = *s;
                    started = true;
                }
                v.push(if started { last as f64 } else { p.first_stack as f64 });
            }
            Series { name: p.name.clone(), colour: *c, values: v, label: String::new() }
        })
        .collect();
    let first = m.hands.first().map(|h| h.number - 1).unwrap_or(0);
    r = r.add_diagram(
        Diagram::Chart(Chart { kind: ChartKind::Lines, title: "Stacks over the match".into(), x_label: "after hand".into(), y_label: "chips ($)".into(), x_start: first, series }),
        "Each player's chips at the end of each hand, in the player's colour (a player's own colour from the lobby; the computer players in other colours). The first point is the stack before the first hand.",
    );
    let bars: Vec<Series> = stats
        .iter()
        .zip(&cols)
        .map(|(p, c)| Series { name: p.name.clone(), colour: *c, values: vec![p.net as f64], label: format!("{}  ({:+.1} BB)", money(p.net), p.net_bb) })
        .collect();
    r = r.add_diagram(Diagram::Chart(Chart { kind: ChartKind::Bars, title: "Net result of the match".into(), x_label: String::new(), y_label: String::new(), x_start: 0, series: bars }), "");

    let moments = key_moments(m);
    if !moments.is_empty() {
        r = r.add_page_break().add_heading("Key moments");
        r = r.add_text(format!(
            "{} hands chosen from the match: the largest pots, the largest swings of equity, the costliest decisions the review flagged and the showdowns. Each diagram shows the table at the end of the hand: the stacks after it with the change, the cards that were shown (your own always; the others only at a showdown{}), the board, the pot, what was done, and at each street, as on the Stats screen, how strong your hand really was (the dot: against the cards the others really held), how strong it looked to you (the ring: against the hands their betting suggested) and what a random hand would have had (the tick); red with an arrow up where you thought it stronger than it was, blue with an arrow down where weaker.",
            moments.len(),
            if m.hands.iter().any(|h| h.seats.iter().any(|s| !s.cards.is_empty() && s.seat != h.viewer && !s.showdown)) { ", or with God Mode on" } else { "" }
        ));
        for mo in &moments {
            let h = &m.hands[mo.hand];
            let mut cap = format!("Why this hand: {}.", mo.reasons.join("; "));
            let story = compact_story(&h.story);
            if !story.is_empty() {
                cap.push('\n');
                cap.push_str(&story);
            }
            let review = clean_review(&h.review);
            if !review.is_empty() {
                cap.push('\n');
                cap.push_str(&review);
            }
            if !h.model_text.is_empty() {
                cap.push_str("\nThe language model's analysis, made during the game:\n");
                cap.push_str(&h.model_text);
            }
            r = r.add_heading(format!("Hand {}", h.number)).add_diagram(Diagram::Poker(table_diagram(h)), cap);
        }
    }

    r = r.add_page_break().add_heading("All hands");
    let rows: Vec<Vec<String>> = m
        .hands
        .iter()
        .map(|h| {
            let mine = h.seats.get(h.viewer).map(|s| cards_text(&s.cards)).unwrap_or_default();
            let shown: Vec<String> = h.seats.iter().filter(|s| s.seat != h.viewer && !s.cards.is_empty()).map(|s| format!("{} {}", s.name, cards_text(&s.cards))).collect();
            let mut res = result_text(h);
            if !shown.is_empty() {
                res.push_str(&format!("; shown: {}", shown.join(", ")));
            }
            if let Some((_, a)) = m.aid_hands.iter().find(|(n, _)| *n == h.number) {
                res.push_str(&format!("; aids: {a}"));
            }
            vec![h.number.to_string(), format!("${}/${}", h.blinds.0, h.blinds.1), mine, cards_text(&h.board), res]
        })
        .collect();
    r.add_table(["Hand", "Blinds", "Your cards", "Board", "Result"].map(String::from).to_vec(), rows)
}

pub fn match_pdf(m: &Match, o: &PdfOptions) -> Vec<u8> {
    match_report(m, o).to_bytes()
}

pub fn file_name(local_iso: &str) -> String {
    let d: String = local_iso.chars().filter(|c| c.is_ascii_digit()).collect();
    let (date, time) = (d.get(0..8).unwrap_or("00000000"), d.get(8..14).unwrap_or("000000"));
    format!("poker_{date}_{time}_match.pdf")
}

pub fn free_path(dir: &std::path::Path, name: &str) -> std::path::PathBuf {
    let (stem, ext) = name.rsplit_once('.').unwrap_or((name, ""));
    let mut p = dir.join(name);
    let mut k = 2;
    while p.exists() {
        p = dir.join(format!("{stem}_{k}.{ext}"));
        k += 1;
    }
    p
}
