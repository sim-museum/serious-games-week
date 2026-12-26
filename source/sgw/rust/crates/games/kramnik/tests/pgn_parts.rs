// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
mod pgn_fixture;

use kramnik::export::{native_pgn, native_pgn_with, standard_pgn};
use kramnik::pgn_ideas::Ideas;
use kramnik::rules::*;
use kramnik::{from_fen, to_fen};
use kramnik::summary::Facts;

#[derive(Debug, Default)]
struct Read {
    tags: Vec<(String, String)>,
    sans: Vec<String>,
    start: String,
    end: String,
    comments: Vec<String>,
}

impl Read {
    fn tag(&self, k: &str) -> Option<&str> {
        self.tags.iter().find(|(n, _)| n == k).map(|(_, v)| v.as_str())
    }
}

#[derive(Clone, Copy)]
struct Pos {
    b: Board,
    turn: Color,
    ep: Option<u8>,
    full: u32,
}

fn key(p: &Pos) -> String {
    let f = to_fen(&p.b, p.turn, None, 0, 1);
    f.split_whitespace().take(2).collect::<Vec<_>>().join(" ")
}

fn check_fen(fen: &str) -> Result<Pos, String> {
    let f: Vec<&str> = fen.split(' ').collect();
    if f.len() != 6 {
        return Err(format!("FEN needs 6 fields: {fen}"));
    }
    let ranks: Vec<&str> = f[0].split('/').collect();
    if ranks.len() != 8 {
        return Err(format!("8 ranks: {fen}"));
    }
    let (mut wk, mut bk) = (0, 0);
    for (r, rank) in ranks.iter().enumerate() {
        let mut n = 0;
        for c in rank.chars() {
            match c {
                '1'..='8' => n += c as usize - '0' as usize,
                'K' | 'Q' | 'R' | 'B' | 'N' | 'P' | 'k' | 'q' | 'r' | 'b' | 'n' | 'p' => {
                    n += 1;
                    wk += (c == 'K') as i32;
                    bk += (c == 'k') as i32;
                    if (c == 'P' || c == 'p') && (r == 0 || r == 7) {
                        return Err(format!("pawn on the edge rank: {fen}"));
                    }
                }
                _ => return Err(format!("bad piece {c}: {fen}")),
            }
        }
        if n != 8 {
            return Err(format!("rank {} has {n} squares: {fen}", 8 - r));
        }
    }
    if (wk, bk) != (1, 1) {
        return Err(format!("kings: {fen}"));
    }
    if f[1] != "w" && f[1] != "b" {
        return Err(format!("side: {fen}"));
    }
    if f[2] != "-" && !f[2].chars().all(|c| "KQkq".contains(c)) {
        return Err(format!("castling: {fen}"));
    }
    if f[2] != "-" {
        return Err(format!("Kramnik Chess has no castling, the field must be '-': {fen}"));
    }
    if f[3] != "-" {
        let b = f[3].as_bytes();
        let want = if f[1] == "w" { b'6' } else { b'3' };
        if b.len() != 2 || !(b'a'..=b'h').contains(&b[0]) || b[1] != want {
            return Err(format!("en passant: {fen}"));
        }
    }
    let half: u32 = f[4].parse().map_err(|_| format!("halfmove: {fen}"))?;
    let full: u32 = f[5].parse().map_err(|_| format!("fullmove: {fen}"))?;
    if full < 1 || half > 150 {
        return Err(format!("counters: {fen}"));
    }
    let (b, turn, ep, _, _) = from_fen(fen)?;
    if in_check(&b, turn.opp()) {
        return Err(format!("the side not to move is in check: {fen}"));
    }
    Ok(Pos { b, turn, ep, full })
}

fn strip(s: &str) -> String {
    s.trim_end_matches(['!', '?']).trim_end_matches(['+', '#']).to_string()
}

fn std_move(p: &Pos, san: &str) -> Result<Move, String> {
    let want = strip(san);
    let ms: Vec<Move> = legal_moves(&p.b, p.turn, p.ep).into_iter().filter(|m| m.kind != MoveKind::SelfCap && strip(&san_of(&p.b, m, p.ep)) == want).collect();
    match ms.len() {
        1 => Ok(ms[0]),
        0 => Err(format!("{san} is not a standard move in {}", key(p))),
        _ => Err(format!("{san} is ambiguous")),
    }
}

fn play(p: &Pos, m: &Move) -> Pos {
    Pos { b: apply_move(&p.b, m), turn: p.turn.opp(), ep: ep_after(m), full: p.full + (p.turn == Color::B) as u32 }
}

fn strict_read(text: &str) -> Result<Vec<Read>, String> {
    let c: Vec<char> = text.chars().collect();
    let mut i = 0;
    let mut games = vec![];
    while i < c.len() {
        while i < c.len() && c[i].is_whitespace() {
            i += 1;
        }
        if i >= c.len() {
            break;
        }
        let mut g = Read::default();
        while i < c.len() && c[i] == '[' {
            let end = c[i..].iter().position(|&x| x == '\n').map_or(c.len(), |k| i + k);
            let line: String = c[i..end].iter().collect();
            let line = line.trim_end();
            let inner = line.strip_prefix('[').and_then(|l| l.strip_suffix(']')).ok_or(format!("bad tag line {line}"))?;
            let (name, val) = inner.split_once(' ').ok_or(format!("bad tag {line}"))?;
            if !name.chars().all(|x| x.is_ascii_alphanumeric() || x == '_') || !val.starts_with('"') || !val.ends_with('"') || val.len() < 2 {
                return Err(format!("bad tag {line}"));
            }
            let v = &val[1..val.len() - 1];
            if v.contains('"') {
                return Err(format!("quote inside a tag value: {line}"));
            }
            g.tags.push((name.to_string(), v.to_string()));
            i = end;
            while i < c.len() && c[i].is_whitespace() {
                i += 1;
            }
        }
        for t in ["Event", "Site", "Date", "Round", "White", "Black", "Result"] {
            if g.tag(t).is_none() {
                return Err(format!("game {} has no {t} tag", games.len() + 1));
            }
        }
        let result = g.tag("Result").unwrap().to_string();
        if !["1-0", "0-1", "1/2-1/2", "*"].contains(&result.as_str()) {
            return Err(format!("Result {result}"));
        }
        let start = match (g.tag("SetUp"), g.tag("FEN")) {
            (Some("1"), Some(f)) => check_fen(f)?,
            (None, None) => Pos { b: init_board(), turn: Color::W, ep: None, full: 1 },
            _ => return Err("FEN without SetUp \"1\" (or the other way round)".into()),
        };
        g.start = key(&start);
        let mut stack: Vec<(Option<Pos>, Pos)> = vec![(None, start)];
        let mut ended = false;
        while i < c.len() && !ended {
            let ch = c[i];
            if ch.is_whitespace() {
                i += 1;
                continue;
            }
            match ch {
                '{' => {
                    let k = c[i + 1..].iter().position(|&x| x == '}').ok_or("unclosed comment")?;
                    let body: String = c[i + 1..i + 1 + k].iter().collect();
                    if body.contains('{') {
                        return Err("'{' inside a comment".into());
                    }
                    if stack.len() == 1 {
                        g.comments.push(body.split_whitespace().collect::<Vec<_>>().join(" "));
                    }
                    i += k + 2;
                }
                ';' => {
                    while i < c.len() && c[i] != '\n' {
                        i += 1;
                    }
                }
                '(' => {
                    let (prev, _) = *stack.last().unwrap();
                    let before = prev.ok_or("a variation before any move")?;
                    stack.push((None, before));
                    i += 1;
                }
                ')' => {
                    if stack.len() < 2 {
                        return Err("')' without '('".into());
                    }
                    stack.pop();
                    i += 1;
                }
                '[' => return Err(format!("'[' in the movetext of game {}", games.len() + 1)),
                _ => {
                    let end = (i..c.len()).find(|&k| c[k].is_whitespace() || "{}();".contains(c[k])).unwrap_or(c.len());
                    let tok: String = c[i..end].iter().collect();
                    i = end;
                    if ["1-0", "0-1", "1/2-1/2", "*"].contains(&tok.as_str()) {
                        if stack.len() != 1 {
                            return Err("a result inside a variation".into());
                        }
                        if tok != result {
                            return Err(format!("result {tok} but the tag says {result}"));
                        }
                        ended = true;
                        continue;
                    }
                    if let Some(n) = tok.strip_prefix('$') {
                        n.parse::<u32>().map_err(|_| format!("bad NAG {tok}"))?;
                        continue;
                    }
                    if tok.starts_with(|x: char| x.is_ascii_digit()) {
                        let (num, dots) = tok.split_at(tok.find('.').ok_or(format!("bad token {tok}"))?);
                        let num: u32 = num.parse().map_err(|_| format!("bad move number {tok}"))?;
                        let p = stack.last().unwrap().1;
                        let ok = match dots {
                            "." => p.turn == Color::W,
                            "..." => p.turn == Color::B,
                            _ => false,
                        };
                        if !ok || num != p.full {
                            return Err(format!("move number {tok} where move {} of {:?} is due", p.full, p.turn));
                        }
                        continue;
                    }
                    let lvl = stack.last_mut().unwrap();
                    let m = std_move(&lvl.1, &tok)?;
                    let next = play(&lvl.1, &m);
                    *lvl = (Some(lvl.1), next);
                    if stack.len() == 1 {
                        g.sans.push(tok);
                    }
                }
            }
        }
        if !ended {
            return Err(format!("game {} has no result at its end", games.len() + 1));
        }
        g.end = key(&stack[0].1);
        if let Some(n) = g.tag("PlyCount") {
            if n.parse::<usize>().ok() != Some(g.sans.len()) {
                return Err(format!("PlyCount {n} but {} moves", g.sans.len()));
            }
        }
        games.push(g);
    }
    Ok(games)
}

const TKSCID: &str = "/usr/games/tkscid";

fn scid(pgn: &str, tag: &str) -> Option<(usize, Vec<usize>, String)> {
    if !std::path::Path::new(TKSCID).exists() {
        eprintln!("Scid is not installed: its check is skipped");
        return None;
    }
    let dir = std::env::temp_dir().join(format!("kramnik_scid_{tag}_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let (file, script) = (dir.join("game.pgn"), dir.join("check.tcl"));
    std::fs::write(&file, pgn).unwrap();
    std::fs::write(
        &script,
        format!(
            "set db [sc_base create {{{}}}]\nset r [sc_base import $db {{{}}}]\nputs \"ERR:[lindex $r 1]:END\"\nset n [sc_base numGames $db]\nputs \"GAMES $n\"\n\
for {{set i 1}} {{$i <= $n}} {{incr i}} {{\n  sc_game load $i\n  set p [string map [list \"\\n\" \" \"] [sc_game pgn -tags 0 -comments 0 -var 0]]\n  puts \"MOVES $p\"\n}}\nsc_base close $db\nexit 0\n",
            dir.join("db").display(),
            file.display()
        ),
    )
    .unwrap();
    let out = std::process::Command::new(TKSCID).arg(&script).env_remove("DISPLAY").env_remove("WAYLAND_DISPLAY").output().ok()?;
    let text = String::from_utf8_lossy(&out.stdout).to_string();
    if std::env::var_os("KRAMNIK_SCID_SHOW").is_some() {
        eprintln!("{text}");
    }
    let _ = std::fs::remove_dir_all(&dir);
    let err = text.split("ERR:").nth(1)?.split(":END").next()?.trim().to_string();
    let games: usize = text.lines().find_map(|l| l.strip_prefix("GAMES "))?.trim().parse().ok()?;
    let moves = text
        .lines()
        .filter_map(|l| l.strip_prefix("MOVES "))
        .map(|l| {
            l.rsplit(']').next().unwrap_or("").split_whitespace().map(|w| w.trim_start_matches(|c: char| c.is_ascii_digit()).trim_start_matches('.')).filter(|w| w.starts_with(|c: char| c.is_ascii_alphabetic())).count()
        })
        .collect();
    Some((games, moves, err))
}

fn check_file(f: &Facts, pgn: &str, tag: &str) -> Vec<Read> {
    let games = strict_read(pgn).unwrap_or_else(|e| panic!("{tag}: {e}\n{pgn}"));
    let scs: Vec<&kramnik::summary::MoveFacts> = f.moves.iter().filter(|m| m.themes.iter().any(|t| t == "self-capture")).collect();
    assert_eq!(games.len(), scs.len() + 1, "{tag}: one game more than self-captures\n{pgn}");
    let written: Vec<String> = games.iter().flat_map(|g| g.sans.iter().map(|s| strip(s))).collect();
    let expect: Vec<String> = f.moves.iter().filter(|m| !m.themes.iter().any(|t| t == "self-capture")).map(|m| strip(&m.san)).collect();
    assert_eq!(written, expect, "{tag}");
    for (k, g) in games.iter().enumerate() {
        let last = k + 1 == games.len();
        assert_eq!(g.tag("Result"), Some(if last { f.result.as_str() } else { "*" }), "{tag}: only the last part has the result");
        for t in ["Event", "Site", "Date", "White", "Black"] {
            assert_eq!(g.tag(t), games[0].tag(t), "{tag}: the parts keep {t}");
        }
        if games.len() > 1 {
            assert_eq!(g.tag("Round"), Some(format!("1.{}", k + 1).as_str()), "{tag}");
        }
        if k > 0 {
            let sc = scs[k - 1];
            let (b, turn, ep, _, _) = from_fen(&sc.fen_before).unwrap();
            let before = to_fen(&b, turn, None, 0, 1).split_whitespace().take(2).collect::<Vec<_>>().join(" ");
            assert_eq!(games[k - 1].end, before, "{tag}: part {k} ends before the self-capture");
            let fen = g.tag("FEN").expect("a later part has a FEN");
            assert_eq!(fen, kramnik::export::fen_after(sc), "{tag}");
            assert!(g.comments.iter().any(|c| c.starts_with("Self-capture: ") && c.contains("was played here; this part")), "{tag}: {:?}", g.comments);
            assert!(games[k - 1].comments.iter().any(|c| c.starts_with("Next: ") && c.contains(&format!("continues in part {}", k + 1))), "{tag}: {:?}", games[k - 1].comments);
        }
    }
    if let Some((n, moves, err)) = scid(pgn, tag) {
        assert!(err.is_empty(), "{tag}: Scid: {err}");
        assert_eq!(n, games.len(), "{tag}: Scid reads every part");
        assert_eq!(moves, games.iter().map(|g| g.sans.len()).collect::<Vec<_>>(), "{tag}: Scid reads every move");
    }
    let (g, bad) = kramnik::load_pgn(pgn, None);
    assert_eq!(bad, None, "{tag}");
    let sans: Vec<String> = g.history.iter().map(|h| strip(&h.san)).collect();
    assert_eq!(sans, f.moves.iter().map(|m| strip(&m.san)).collect::<Vec<_>>(), "{tag}: the whole game comes back");
    games
}

fn ideas_for(f: &Facts) -> Ideas {
    let mut i = Ideas { writer: Some("stub model".into()), ..Ideas::default() };
    for p in kramnik::pgn_ideas::key_moments(f, 8) {
        i.by_ply.insert(p, "The line brings a piece to an active square and keeps the king safe.".into());
    }
    i
}

#[test]
fn the_po_game_is_valid_pgn_in_both_files() {
    let f = pgn_fixture::po_game();
    let std = standard_pgn(&f);
    let games = check_file(&f, &std, "po_standard");
    assert_eq!(games.len(), 2);
    let ann = native_pgn_with(&f, &ideas_for(&f));
    let games = check_file(&f, &ann, "po_annotated");
    assert_eq!(games[1].tag("FEN"), Some("8/1k6/2pP1p2/p1p2K1p/2P4P/P7/8/8 b - - 0 40"));
    let flat = ann.split_whitespace().collect::<Vec<_>>().join(" ");
    assert!(flat.contains("{ Self-capture: 40. Ke4xf5 (own pawn) was played here; this part (2 of 2) starts after it. } 40... Kc8"), "{ann}");
    assert!(flat.contains("39... Kb7 { [%eval +2.68] } { Next: 40. Ke4xf5 (own pawn), a self-capture (legal only in Kramnik Chess), which standard PGN cannot write as a move; the game continues in part 2 of 2 (Round 1.2)."), "{ann}");
    assert!(!ann.contains("[Variant"), "an unknown variant name makes some programs refuse the file");
    check_file(&f, &native_pgn(&f), "po_annotated_plain");
}

#[test]
fn three_self_captures_first_middle_and_last() {
    let f = pgn_fixture::facts(
        "g1e2 d7d5 e2g3 a8a7 b1c3 d8d5",
        &[30, -20, 10, 40, -60, 50, 120],
        &["g1f3 g8f6", "d7d5 e2g3", "e2g3 c8g4 f2f3", "a8a7 b1c3", "e2e4 d5e4 g3e4", "d8d5 c3d5 a7a2"],
        "1-0",
    );
    let pgn = standard_pgn(&f);
    let games = check_file(&f, &pgn, "three_standard");
    assert_eq!(games.len(), 4, "{pgn}");
    assert!(games[0].sans.is_empty() && games[3].sans.is_empty(), "the first and last parts have no moves");
    assert_eq!(games[3].tag("Result"), Some("1-0"));
    assert!(games[3].comments.iter().any(|c| c.contains("The game ended in this position: 1-0.")), "{:?}", games[3].comments);
    assert!(games[0].comments.iter().any(|c| c.starts_with("Next: 1. Ng1xe2 (own pawn)")), "{:?}", games[0].comments);
    assert!(games[2].comments.iter().any(|c| c.starts_with("Next: 3... Qd8xd5 (own pawn)")), "{:?}", games[2].comments);
    assert_eq!(games[1].tag("FEN"), Some("rnbqkbnr/pppppppp/8/8/8/8/PPPPNPPP/RNBQKB1R b - - 0 1"));
    assert_eq!(games[3].tag("FEN"), Some("1nb1kbnr/rpp1pppp/8/3q4/8/2N3N1/PPPP1PPP/R1BQKB1R w - - 0 4"));
    let ann = native_pgn_with(&f, &ideas_for(&f));
    check_file(&f, &ann, "three_annotated");
    let f = pgn_fixture::facts("g1e2 d8d7 e2g3", &[30, 20, 10, 0], &["g1f3", "d8d7", "e2g3"], "*");
    let games = check_file(&f, &standard_pgn(&f), "row_standard");
    assert_eq!(games.iter().map(|g| g.sans.len()).collect::<Vec<_>>(), vec![0, 0, 1]);
    check_file(&f, &native_pgn(&f), "row_annotated");
}

#[test]
fn a_game_without_self_captures_is_one_game() {
    let f = pgn_fixture::facts("e2e4 e7e5 g1f3", &[30, 20, 30, 20], &["e2e4", "e7e5", "g1f3"], "*");
    for pgn in [standard_pgn(&f), native_pgn(&f)] {
        let games = check_file(&f, &pgn, "plain");
        assert_eq!(games.len(), 1);
        assert_eq!(games[0].tag("Round"), Some("-"));
        assert!(games[0].tag("FEN").is_none());
    }
}

#[test]
fn the_strict_reader_refuses_what_it_should() {
    let ok = "[Event \"x\"]\n[Site \"x\"]\n[Date \"x\"]\n[Round \"-\"]\n[White \"x\"]\n[Black \"x\"]\n[Result \"*\"]\n\n1. e4 e5 *\n";
    assert!(strict_read(ok).is_ok());
    assert!(strict_read(&ok.replace("1. e4 e5", "1. Nxe2")).is_err(), "a self-capture");
    assert!(strict_read(&ok.replace("1. e4 e5", "1. e4 1. e5")).is_err(), "a wrong move number");
    assert!(strict_read(&ok.replace(" *\n", " 1-0\n")).is_err(), "a result that is not the tag's");
    assert!(strict_read(&ok.replace("[Round \"-\"]\n", "")).is_err(), "no Round tag");
    assert!(strict_read(&ok.replace("1. e4 e5", "1. e4 { open")).is_err(), "an open comment");
    assert!(check_fen("8/8/8/8/8/8/8/8 w - - 0 1").is_err());
    assert!(check_fen("rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1").is_err(), "no castling in this variant");
}
