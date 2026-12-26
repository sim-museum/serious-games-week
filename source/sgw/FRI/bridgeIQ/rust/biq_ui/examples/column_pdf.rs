// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use biq_core::models::*;
use biq_core::sgw;
use biq_ui::annotate_pdf::column::{self, Column, Play};
use std::path::PathBuf;

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let mut out: Option<PathBuf> = None;
    let mut files = vec![];
    let (mut scan, mut dump, mut verify, mut only, mut prose) = (false, false, false, None::<i64>, None::<serde_json::Value>);
    let mut it = args.iter();
    while let Some(a) = it.next() {
        match a.as_str() {
            "--scan" => scan = true,
            "--dump" => dump = true,
            "--verify" => verify = true,
            "--prose" => prose = it.next().map(|p| serde_json::from_str(&std::fs::read_to_string(p).expect("prose file")).expect("prose json")),
            "--board" => only = it.next().and_then(|v| v.parse().ok()),
            _ if out.is_none() => out = Some(PathBuf::from(a)),
            _ => files.push(PathBuf::from(a)),
        }
    }
    let out = out.expect("OUT_DIR FILE...");
    std::fs::create_dir_all(&out).expect("out dir");
    biq_core::dds::set_background_thread();
    for path in files {
        let f = match sgw::read_file(&path) {
            Ok(f) => f,
            Err(e) => {
                eprintln!("{}: {e}", path.display());
                continue;
            }
        };
        let stem = path.file_stem().map(|s| s.to_string_lossy().to_string()).unwrap_or_default();
        let mut numbers: Vec<i64> = f.boards.iter().map(|b| b.number).collect();
        numbers.dedup();
        for n in numbers {
            if only.is_some_and(|o| o != n) {
                continue;
            }
            let rooms: Vec<&sgw::SgwBoard> = f.boards.iter().filter(|b| b.number == n).collect();
            let open = rooms.iter().find(|b| b.room.eq_ignore_ascii_case("open")).or(rooms.first()).copied().unwrap();
            let closed = rooms.iter().find(|b| b.room.eq_ignore_ascii_case("closed") && !std::ptr::eq(*b, &open)).copied();
            if open.tricks.iter().filter(|t| t.cards.len() == 4).count() == 0 || open.hands.iter().any(|h| h.len() != 13) {
                continue;
            }
            let mut facts = column::facts_from_boards(open, closed, &f.scoring);
            biq_ui::annotate_ui::complete(&mut facts);
            let mut col = Column::build(&facts);
            if let Some(v) = &prose {
                let n = col.with_model(&facts, "scripted test text (no model)", &|_| Ok(v.clone()));
                for para in col.paras() {
                    if !para.by_model {
                        if let Some(t) = v["paragraphs"].as_array().and_then(|a| a.iter().find(|x| x["id"] == para.id.as_str())) {
                            println!("   refused [{}]: {:?}", para.id, column::check_prose(t["text"].as_str().unwrap_or(""), para).err());
                        }
                    }
                }
                println!("   scripted prose: {n} paragraph(s) kept");
            }
            if verify {
                let bad = check(&facts, &col);
                println!("   verify board {n}: {}", if bad.is_empty() { "every number agrees with the solver".to_string() } else { bad.join("; ") });
            }
            if scan || dump {
                let room = &facts.open;
                let p = Play::of(&facts, room).unwrap();
                let st = column::steps(&p);
                let errs: Vec<String> = st
                    .iter()
                    .filter(|s| s.after != s.before)
                    .map(|s| format!("t{} {} {} {}->{}", s.trick, seat_to_char(s.seat), biq_ui::annotate::card_sym(s.card), s.before, s.after))
                    .collect();
                println!("== {} board {n}: {} | closed: {} | {}", path.display(), biq_ui::annotate::result_text(room), facts.closed.as_ref().map(biq_ui::annotate::result_text).unwrap_or_default(), col.headline);
                println!("   errors: {}", errs.join(", "));
                if dump {
                    for s in &st {
                        let opts: Vec<String> = s.options.iter().map(|(c, v)| format!("{}={v}", biq_ui::annotate::card_sym(*c))).collect();
                        println!("   #{:02} t{} {} played {} decl {}->{} | {}", s.idx, s.trick, seat_to_char(s.seat), biq_ui::annotate::card_sym(s.card), s.before, s.after, opts.join(" "));
                    }
                    let techs = column::techniques(&facts.hands, &room.tricks, 0, p.trump, Some(&st));
                    for t in techs {
                        println!("   tech {:?} {} {} {:?} t{} ok={} driven={:?} n={}", t.kind, seat_to_char(t.seat), t.suit, t.cards.iter().map(|c| biq_ui::annotate::card_sym(*c)).collect::<Vec<_>>(), t.trick, t.ok, t.driven.iter().map(|c| biq_ui::annotate::card_sym(*c)).collect::<Vec<_>>(), t.count);
                    }
                    println!("   HEADLINE {}", col.headline);
                    for para in col.paras() {
                        println!("   [{}] {}", para.id, para.text);
                    }
                }
                if scan {
                    continue;
                }
            }
            let target = out.join(format!("{stem}_board{n}.pdf"));
            let bytes = biq_ui::annotate_pdf::report_with(&facts, &col).to_bytes();
            std::fs::write(&target, bytes).expect("write pdf");
            println!("wrote {}", target.display());
        }
    }
    biq_core::game::exit_clean(0);
}

fn check(f: &biq_ui::annotate::Facts, col: &Column) -> Vec<String> {
    use biq_core::play::dd_cards;
    let mut bad = vec![];
    let room = &f.open;
    let Some(c) = room.contract else { return bad };
    let p = Play::of(f, room).unwrap();
    let st = column::steps(&p);
    if let (Some(dd), Some(s0)) = (&f.dd, st.first()) {
        let k = if c.suit == NOTRUMP { 4 } else { c.suit as usize };
        if dd.table[c.declarer as usize][k] != Some(s0.before) {
            bad.push(format!("table solver {:?} v. {} at the lead", dd.table[c.declarer as usize][k], s0.before));
        }
    }
    let hands = [0, 1, 2, 3].map(|s| Some(Hand { cards: f.hands[s].clone() }));
    let target = c.target_tricks();
    for t in &col.turns {
        let Some((seat, cards)) = dd_cards::card_tricks(&hands, &room.tricks, t.step.idx as i64, p.trump) else {
            bad.push(format!("trick {}: no solution", t.step.trick));
            continue;
        };
        let marks: Vec<_> = t.deal.marks.iter().filter(|m| m.seat == seat as usize && !m.note.is_empty()).collect();
        if marks.len() != cards.len() {
            bad.push(format!("trick {}: {} numbers for {} cards", t.step.trick, marks.len(), cards.len()));
        }
        for (card, v) in &cards {
            let code = biq_ui::annotate::pbn_card_text(*card);
            match marks.iter().find(|m| m.card == code) {
                Some(m) if m.note == v.to_string() => {}
                m => bad.push(format!("trick {} {}: {:?} v. {v}", t.step.trick, code, m.map(|m| &m.note))),
            }
        }
        let decl = |v: i32| if (seat & 1) == (c.declarer & 1) { v } else { 13 - v };
        let flow = t.deal.flow.as_ref().unwrap();
        for row in &flow.rows {
            let Some(res) = row.nodes.get(1) else { continue };
            let n: i32 = res.title.split_whitespace().next().and_then(|x| x.parse().ok()).unwrap_or(-1);
            if !cards.iter().any(|(_, v)| decl(*v) == n) {
                bad.push(format!("trick {}: chart says {n} tricks, no card gives that", t.step.trick));
            }
            let s = biq_core::scoring::calculate_contract_score(&c, n, f.vul.is_vulnerable(c.declarer)) as i64;
            let ns = if seat_is_ns(c.declarer) { s } else { -s };
            let want = format!("N/S {}", if ns > 0 { format!("+{ns}") } else { ns.to_string() });
            if !res.lines.iter().any(|l| l.starts_with(&want)) {
                bad.push(format!("trick {}: chart score {:?} v. {want}", t.step.trick, res.lines));
            }
            if let Some(cl) = &f.closed {
                let imps = biq_core::scoring::diff_to_imps(ns - cl.ns_score) as i64;
                let w = format!("{} IMP", if imps > 0 { format!("+{imps}") } else { imps.to_string() });
                if !res.lines.iter().any(|l| l.contains(&w)) {
                    bad.push(format!("trick {}: IMPs {:?} v. {w}", t.step.trick, res.lines));
                }
            }
            let made = n >= target;
            if res.lines.first().is_some_and(|l| l.contains("made") != made) {
                bad.push(format!("trick {}: {:?} but {n} tricks", t.step.trick, res.lines[0]));
            }
        }
    }
    bad
}
