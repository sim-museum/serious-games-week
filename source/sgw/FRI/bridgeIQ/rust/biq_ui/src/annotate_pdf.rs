// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
#[path = "column.rs"]
pub mod column;

use crate::annotate::{self, call_sym, card_sym, parse_ai, result_text, seat_word, Facts, Room, LABEL_ANALYSIS, LABEL_COMPARISON, PROGRAM};
use biq_core::models::*;
use iq_report::{Diagram, Meta, Report};

const SYM: [char; 4] = ['\u{2660}', '\u{2665}', '\u{2666}', '\u{2663}'];

fn vul_words(v: Vulnerability) -> &'static str {
    match v {
        Vulnerability::None => "None",
        Vulnerability::NS => "N/S",
        Vulnerability::EW => "E/W",
        Vulnerability::Both => "All",
    }
}

fn running(room: &Room, upto_trick: usize) -> (usize, usize) {
    let mut ns = 0;
    for t in room.tricks.iter().take(upto_trick) {
        if t.winner.map(seat_is_ns).unwrap_or(false) {
            ns += 1;
        }
    }
    (ns, upto_trick.min(room.tricks.len()) - ns)
}

pub fn report(f: &Facts) -> Report {
    report_with(f, &column::Column::build(f))
}

fn without_names(text: &str) -> String {
    const OK: &[&str] = &["North", "South", "East", "West", "North-South", "East-West", "NT", "IMP", "IMPs", "Pass", "Double", "Redouble", "N/S", "E/W"];
    iq_llm::brief::sentences(text)
        .into_iter()
        .filter(|s| column::named(s).capitals.iter().all(|w| OK.contains(&w.as_str())))
        .collect::<Vec<_>>()
        .join(" ")
}

pub fn report_with(f: &Facts, col: &column::Column) -> Report {
    let [y, mo, d, hh, mm] = f.when;
    let mut meta = Meta::new(col.headline.clone()).creator(PROGRAM);
    meta = meta.row("Board", format!("{}, dealer {}, vulnerable: {}, {} scoring", f.board, seat_word(f.dealer), vul_words(f.vul), if f.scoring == "IMP" { "IMP" } else { &f.scoring }));
    meta = meta.row("This room", result_text(&f.open));
    if let Some(c) = &f.closed {
        meta = meta.row("Other room", format!("{} (the computer at all four seats)", result_text(c)));
    }
    if let Some(ns) = f.ns_imps() {
        meta = meta.row("IMPs", if ns == 0 { "no swing".to_string() } else { format!("{} to {}", ns.abs(), if ns > 0 { "North-South" } else { "East-West" }) });
    }
    meta = meta.row("Played", format!("{y:04}-{mo:02}-{d:02} {hh:02}:{mm:02}"));
    if !f.table_notes.is_empty() {
        meta = meta.row("At the table", f.table_notes.join(" "));
    }
    let mut r = Report::new(meta);
    r = r.add_byline(col.byline());
    if let Some(deal) = &col.deal {
        r = r.add_diagram(Diagram::Deal(deal.clone()), col.deal_caption.clone());
    }
    r = r.add_text(col.setting.text.clone());
    for t in &col.turns {
        r = r.add_heading(t.heading.clone());
        r = r.add_text(t.para.text.clone());
        r = r.add_diagram(Diagram::Deal(t.deal.clone()), format!("{} {}", t.deal_caption, t.flow_caption));
    }
    if let Some(o) = &col.other {
        r = r.add_heading("The other room");
        r = r.add_text(o.text.clone());
    }
    if let Some(l) = &col.lesson {
        r = r.add_heading("The lesson");
        r = r.add_move_text(l.text.clone());
    }
    if !f.table_notes.is_empty() {
        r = r.add_heading("At the table");
        r = r.add_text(f.table_notes.join(" "));
    }
    r = r.add_heading("The record");
    r = record(r, f, &f.open, "this room");
    if let Some(c) = &f.closed {
        r = record(r, f, c, "the other room");
    }
    if let Some(dd) = &f.dd {
        if dd.table.iter().all(|row| row.iter().all(|x| x.is_some())) {
            let head = vec!["Tricks double dummy".to_string(), "NT".into(), SYM[0].to_string(), SYM[1].to_string(), SYM[2].to_string(), SYM[3].to_string()];
            let rows: Vec<Vec<String>> = [NORTH, SOUTH, EAST, WEST]
                .iter()
                .map(|&s| std::iter::once(format!("{} declares", seat_word(s))).chain([4usize, 0, 1, 2, 3].iter().map(|&k| dd.table[s as usize][k].unwrap_or(0).to_string())).collect())
                .collect();
            r = r.add_table(head, rows);
        }
        if !dd.par_score.trim().is_empty() {
            r = r.add_comment(format!("Par: {}{}.", dd.par_score.trim(), if dd.par_contracts.trim().is_empty() { String::new() } else { format!(" ({})", dd.par_contracts.trim()) }));
        }
    }
    if !f.variations.is_empty() {
        r = r.add_heading("Your variations");
        for (i, v) in f.variations.iter().enumerate() {
            r = r.add_comment(v.text(i + 1, f.dealer));
        }
    }
    for kind in [LABEL_COMPARISON, LABEL_ANALYSIS] {
        let Some(a) = f.ai_of(kind).last().cloned() else { continue };
        let p = parse_ai(&a.text);
        let (v, t) = (without_names(&p.verdict), without_names(&p.takeaway));
        if v.is_empty() && t.is_empty() {
            continue;
        }
        let mut line = format!("{kind} (written by: {})", a.writer);
        if !v.is_empty() {
            line += &format!(". Verdict: {}", v.trim_end_matches('.'));
        }
        if !t.is_empty() {
            line += &format!(". Takeaway: {}", t.trim_end_matches('.'));
        }
        r = r.add_comment(line + ".");
        for pt in &p.points {
            let t = without_names(&format!("{}. {}", pt.head(), pt.body()));
            if !t.trim().is_empty() {
                r = r.add_comment(t);
            }
        }
    }
    r = r.add_comment(format!("Deal code (Deal > Enter Deal reads it): {}. The whole board in one line (LIN): {}", f.deal_code(), annotate::lin(f, false)));
    r
}

fn record(mut r: Report, f: &Facts, room: &Room, label: &str) -> Report {
    let _ = f;
    if room.tricks.is_empty() {
        return r;
    }
    let mut auction = String::new();
    for (i, b) in room.auction.iter().enumerate() {
        if i > 0 {
            auction.push_str(", ");
        }
        auction.push_str(&format!("{} {}", seat_to_char(((f.dealer as usize + i) % 4) as Seat), call_sym(b)));
    }
    if auction.is_empty() {
        auction = "not recorded".into();
    }
    r = r.add_comment(format!("The play in {label} ({}). Auction: {auction}.", result_text(room)));
    let head = ["Trick", "Lead", "1st", "2nd", "3rd", "4th", "Won by", "N/S - E/W"].map(String::from).to_vec();
    let mut rows: Vec<Vec<String>> = vec![];
    for (ti, t) in room.tricks.iter().enumerate() {
        let n = ti + 1;
        let (ns, ew) = running(room, n);
        let mut row = vec![n.to_string(), seat_to_char(t.leader).to_string()];
        for (j, card) in t.cards.iter().enumerate() {
            let s = ((t.leader as usize + j) % 4) as Seat;
            row.push(format!("{} {}{}", seat_to_char(s), card_sym(*card), if t.winner == Some(s) { " +" } else { "" }));
        }
        row.push(t.winner.map(|w| seat_word(w).to_string()).unwrap_or_default());
        row.push(format!("{ns} - {ew}"));
        rows.push(row);
    }
    r = r.add_table(head, rows);
    if room.tricks.len() < 13 {
        r = r.add_comment(format!("The last {} tricks were claimed: declarer took {} in all.", 13 - room.tricks.len(), room.declarer_tricks));
    }
    r
}
