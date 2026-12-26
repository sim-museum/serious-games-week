// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use go::annotated::{self, Describer, Ideas};
use go::game::Game;
use go::sgf::{parse_sgf, Colour, Move, Tree};
use iq_llm::Request;
use serde_json::{json, Value};

#[derive(Debug)]
struct SNode {
    props: Vec<(String, Vec<String>)>,
}

#[derive(Debug)]
struct STree {
    nodes: Vec<SNode>,
    vars: Vec<STree>,
}

fn strict_parse(s: &str) -> Result<Vec<STree>, String> {
    let b = s.as_bytes();
    let mut i = 0;
    let ws = |i: &mut usize| {
        while *i < b.len() && b[*i].is_ascii_whitespace() {
            *i += 1;
        }
    };
    fn tree(b: &[u8], i: &mut usize, ws: &dyn Fn(&mut usize)) -> Result<STree, String> {
        if b.get(*i) != Some(&b'(') {
            return Err(format!("expected ( at {i}"));
        }
        *i += 1;
        ws(i);
        let mut t = STree { nodes: vec![], vars: vec![] };
        while b.get(*i) == Some(&b';') {
            *i += 1;
            ws(i);
            let mut props = vec![];
            while *i < b.len() && b[*i].is_ascii_uppercase() {
                let st = *i;
                while *i < b.len() && b[*i].is_ascii_uppercase() {
                    *i += 1;
                }
                let id = String::from_utf8(b[st..*i].to_vec()).unwrap();
                ws(i);
                let mut vals = vec![];
                while b.get(*i) == Some(&b'[') {
                    *i += 1;
                    let mut v = vec![];
                    loop {
                        match b.get(*i) {
                            None => return Err(format!("value of {id} not closed")),
                            Some(b'\\') => {
                                v.push(*b.get(*i + 1).ok_or("escape at the end")?);
                                *i += 2;
                            }
                            Some(b']') => {
                                *i += 1;
                                break;
                            }
                            Some(&c) => {
                                v.push(c);
                                *i += 1;
                            }
                        }
                    }
                    vals.push(String::from_utf8(v).map_err(|_| "value is not UTF-8")?);
                    ws(i);
                }
                if vals.is_empty() {
                    return Err(format!("property {id} without a value at {i}"));
                }
                if props.iter().any(|(p, _): &(String, Vec<String>)| *p == id) {
                    return Err(format!("property {id} twice in a node at {i}"));
                }
                props.push((id, vals));
            }
            t.nodes.push(SNode { props });
        }
        if t.nodes.is_empty() {
            return Err(format!("a game tree without a node at {i}"));
        }
        while b.get(*i) == Some(&b'(') {
            t.vars.push(tree(b, i, ws)?);
            ws(i);
        }
        if b.get(*i) != Some(&b')') {
            return Err(format!("expected ) at {i}, found {:?}", b.get(*i).map(|c| *c as char)));
        }
        *i += 1;
        ws(i);
        Ok(t)
    }
    ws(&mut i);
    let mut out = vec![];
    while i < b.len() {
        out.push(tree(b, &mut i, &ws)?);
    }
    if out.is_empty() {
        return Err("no game tree".into());
    }
    Ok(out)
}

fn strict_check(t: &STree, size: usize, root: bool) -> Result<usize, String> {
    const ROOT_ONLY: [&str; 6] = ["GM", "FF", "SZ", "CA", "AP", "ST"];
    const SETUP: [&str; 3] = ["AB", "AW", "AE"];
    let mut n = 0;
    for (k, node) in t.nodes.iter().enumerate() {
        let has = |p: &str| node.props.iter().any(|(id, _)| id == p);
        if !(root && k == 0) && ROOT_ONLY.iter().any(|p| has(p)) {
            return Err("a root property outside the root".into());
        }
        let moves = ["B", "W"].iter().filter(|p| has(p)).count();
        if moves > 1 {
            return Err("B and W in one node".into());
        }
        if moves == 1 && SETUP.iter().any(|p| has(p)) {
            return Err("a move and setup stones in one node".into());
        }
        for (id, vals) in &node.props {
            if ["B", "W", "AB", "AW", "AE"].contains(&id.as_str()) {
                for v in vals {
                    let ok = (id.len() == 1 && v.is_empty())
                        || (v.len() == 2 && v.bytes().all(|c| c.is_ascii_lowercase() && ((c - b'a') as usize) < size));
                    if !ok {
                        return Err(format!("{id}[{v}] is not a point of the board"));
                    }
                }
                n += (id.len() == 1) as usize;
            }
        }
    }
    for v in &t.vars {
        n += strict_check(v, size, false)?;
    }
    Ok(n)
}

fn analysed_game() -> Game {
    let bytes = std::fs::read(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../tools/go_ui/shots/report_game.sgf")).unwrap();
    Game::from_sgf_bytes(&bytes).unwrap()
}

fn gtp(m: &str, c: Colour) -> Move {
    Move::from_gtp(m, c).unwrap()
}

fn analyse(g: &mut Game, id: usize, lead: f64, pv: &[&str]) {
    let wr = 1.0 / (1.0 + (-lead / 5.0).exp());
    let mut aj = json!({"rootInfo": {"scoreLead": lead, "winrate": wr, "visits": 100},
        "moveInfos": [{"move": pv[0], "pv": pv, "scoreLead": lead, "winrate": wr, "order": 0, "visits": 80}]});
    g.tree.set_analysis(id, &mut aj, None, false, false, false).unwrap();
}

fn small_game() -> (Game, usize) {
    let mut g = Game::new_game(&[("SZ", "9"), ("KM", "0.5"), ("PB", "Zoë [the \\ player]"), ("PW", "Computer"), ("DT", "2026-12-11")], 2).unwrap();
    let seq = [("C7", Colour::W), ("E5", Colour::B), ("pass", Colour::W), ("D4", Colour::B), ("F3", Colour::W)];
    let leads = [5.0, 4.5, 4.0, 4.2, 9.0];
    let lines: [&[&str]; 5] = [&["E5", "C5", "D4", "B3"], &["E5"], &["D4", "E4"], &["D4"], &["C5", "B5", "D5", "B4", "E6", "A5", "F6", "F7", "G7"]];
    analyse(&mut g, 0, 2.0, lines[0]);
    let mut last = 0;
    for (k, (m, c)) in seq.iter().enumerate() {
        let id = g.play(gtp(m, *c), false).unwrap();
        let next_line: &[&str] = if k + 1 < lines.len() { lines[k + 1] } else { &["A1"] };
        analyse(&mut g, id, leads[k], next_line);
        last = id;
    }
    g.end_states.insert(last, "W+R".into());
    (g, last)
}

struct Stub;
impl Describer for Stub {
    fn ask(&self, req: &Request) -> Result<Value, String> {
        if req.prompt.contains("Move played in the game: White C7") {
            Ok(json!({"idea": "White takes E5 at the centre first and then works with C5 and D4 to keep the black stones apart."}))
        } else {
            Ok(json!({"idea": "White should play K10 instead, the best move."}))
        }
    }
    fn model_id(&self) -> String {
        "stub".into()
    }
    fn writer(&self) -> String {
        "online model".into()
    }
}

fn scratch() -> std::path::PathBuf {
    let d = std::env::temp_dir().join(format!("go_annotated_test_{}", std::process::id()));
    std::fs::create_dir_all(&d).unwrap();
    d
}

#[test]
fn small_game_has_every_move_variations_at_the_first_and_last_move_and_reads_back() {
    let (g, last) = small_game();
    let a = annotated::collect(&g.tree, last, ("B", "W"), g.end_states.get(&last).map(String::as_str), 8);
    assert_eq!(a.moves.len(), 5);
    assert_eq!(a.setup.handicap, 2);
    assert_eq!(a.setup.result, "W+R");
    let idx: Vec<usize> = a.moments.iter().map(|m| m.index).collect();
    assert_eq!(idx, vec![0, 4], "the first and the last move are key moments: {idx:?}");
    assert_eq!(a.moments[1].line.len(), annotated::VARIATION_MOVES, "lines are cut to eight moves");
    let out = annotated::explain(&a, &Stub, None, None, 8, &|| false, &mut |_, _, _| {});
    assert_eq!((out.total, out.asked, out.failed), (2, 2, 1));
    assert!(out.ideas.get(1).unwrap().contains("E5"));
    let sgf = annotated::to_sgf(&a, &out.ideas);
    eprintln!("{sgf}");
    let trees = strict_parse(&sgf).expect("strict SGF");
    assert_eq!(trees.len(), 1);
    let moves = strict_check(&trees[0], 9, true).unwrap();
    assert_eq!(moves, 5 + 4 + 8, "main line plus the two engine lines");
    let root = &trees[0].nodes[0];
    let get = |k: &str| root.props.iter().find(|(p, _)| p == k).map(|(_, v)| v.clone());
    assert_eq!(get("GM").unwrap(), vec!["1"]);
    assert_eq!(get("FF").unwrap(), vec!["4"]);
    assert_eq!(get("SZ").unwrap(), vec!["9"]);
    assert_eq!(get("HA").unwrap(), vec!["2"]);
    assert_eq!(get("RE").unwrap(), vec!["W+R"]);
    assert_eq!(get("PB").unwrap(), vec!["Zoë [the \\ player]"], "] and \\ escaped and read back");
    assert_eq!(get("AB").unwrap().len(), 2, "handicap stones as AB");
    assert_eq!(trees[0].nodes.len(), 1);
    assert_eq!(trees[0].vars.len(), 2);
    let var1 = &trees[0].vars[1];
    let c = &var1.nodes[0].props.iter().find(|(p, _)| p == "C").unwrap().1[0];
    assert!(c.contains("The engine's line instead of move 1 (White C7): W E5 B C5 W D4 B B3"), "{c}");
    assert!(c.contains("Why: White takes E5"), "{c}");
    let t = parse_sgf(&sgf).unwrap();
    let mut main = vec![];
    let mut id = 0;
    while let Some(&c) = t.node(id).children.first() {
        id = c;
        main.push(t.single_move(id).unwrap().unwrap());
    }
    let want: Vec<Move> = a.moves.iter().map(|m| m.mv).collect();
    assert_eq!(main, want);
    assert!(main[2].is_pass(), "the pass is kept");
    assert_eq!(t.node(0).children.len(), 2);
    let before_last = t.node(id).parent.unwrap();
    assert_eq!(t.node(before_last).children.len(), 2, "the variation at the last move");
    let m1 = &t.node(t.node(0).children[0]);
    let c1 = m1.get("C").map(String::from).unwrap_or_else(|| m1.note.clone());
    assert!(c1.contains("Move 1: White C7") && c1.contains("Black win rate") && c1.contains("score lead B+") || c1.contains("score lead W+"), "{c1}");
    assert!(sgf.contains("SBKV["), "win rates for review programs");
    assert!(sgf.contains("BM[1]") || sgf.contains("BM[2]"));
    let r = annotated::to_report(&a, &out.ideas);
    assert_eq!(r.diagrams(), 2);
    let s = iq_report::check::check(&r.to_bytes()).expect("valid pdf");
    let text: String = (0..s.pages).map(|p| s.page_text(p)).collect();
    assert!(text.contains("Zo\u{eb} [the \\ player]") && text.contains("W+R") && text.contains("handicap 2"));
    let dir = scratch();
    let (sgf_p, pdf_p) = annotated::save(&a, &out.ideas, &dir.join("go_test_annotated")).unwrap();
    assert!(sgf_p.ends_with("go_test_annotated.sgf") && pdf_p.ends_with("go_test_annotated.pdf"));
    gnugo_reads(&sgf_p, 5);
    let _ = std::fs::remove_file(sgf_p);
    let _ = std::fs::remove_file(pdf_p);
    let _ = std::fs::remove_dir(&dir);
}

#[test]
fn analysed_game_keeps_all_moves_and_at_most_eight_variations() {
    let mut g = analysed_game();
    let mut path = vec![0];
    while let Some(&c) = g.tree.node(*path.last().unwrap()).children.first() {
        path.push(c);
    }
    let end = *path.last().unwrap();
    let gtps: Vec<String> = path.iter().skip(1).map(|&id| g.tree.single_move(id).unwrap().unwrap().gtp()).collect();
    let mut lead = 0.0;
    for (k, &id) in path.iter().enumerate() {
        if k > 0 {
            let mover = g.tree.single_move(id).unwrap().unwrap().player.unwrap();
            let loss = if k % 10 == 0 { 1.0 + (k % 7) as f64 } else { 0.1 };
            lead -= if mover == Colour::B { loss } else { -loss };
        }
        let line: Vec<&str> = gtps.iter().skip(k + 1).take(9).map(String::as_str).collect();
        let line = if line.is_empty() { vec!["pass"] } else { line };
        analyse(&mut g, id, lead, &line);
    }
    let a = annotated::collect(&g.tree, end, ("B", "W"), None, annotated::DEFAULT_MAX_MOMENTS);
    assert!(a.moves.len() > 100, "{}", a.moves.len());
    assert_eq!(a.analysed, a.moves.len());
    assert_eq!(a.moments.len(), 8);
    let mut losses: Vec<f64> = a.moves.iter().filter_map(|m| m.loss).filter(|&l| l >= 1.0).collect();
    losses.sort_by(|x, y| y.partial_cmp(x).unwrap());
    let mut picked: Vec<f64> = a.moments.iter().map(|m| a.moves[m.index].loss.unwrap()).collect();
    picked.sort_by(|x, y| y.partial_cmp(x).unwrap());
    assert_eq!(picked, losses[..8].to_vec());
    let named = a.moves.iter().filter(|m| !m.names.is_empty()).count();
    assert!(named * 2 > a.moves.len(), "most moves have a name: {named} of {}", a.moves.len());
    let all: Vec<&String> = a.moves.iter().flat_map(|m| &m.names).collect();
    for want in ["hane", "atari", "stretch (nobi)"] {
        assert!(all.iter().any(|n| n.as_str() == want), "{want} among the names");
    }
    let sgf = annotated::to_sgf(&a, &Ideas::default());
    let trees = strict_parse(&sgf).expect("strict SGF");
    let n = strict_check(&trees[0], 19, true).unwrap();
    let var_moves: usize = a.moments.iter().map(|m| m.line.len()).sum();
    assert_eq!(n, a.moves.len() + var_moves);
    assert!(a.moments.iter().all(|m| m.line.len() <= 8));
    assert!(!sgf.contains("Why:"));
    assert!(sgf.contains("The biggest mistakes: move"));
    let t = parse_sgf(&sgf).unwrap();
    let mut count = 0;
    let mut id = 0;
    while let Some(&c) = t.node(id).children.first() {
        id = c;
        count += 1;
    }
    assert_eq!(count, a.moves.len());
    let r = annotated::to_report(&a, &Ideas::default());
    let s = iq_report::check::check(&r.to_bytes()).expect("valid pdf");
    assert!(s.pages >= 3);
    let dir = scratch();
    let (sgf_p, pdf_p) = annotated::save(&a, &Ideas::default(), &dir.join("go_report_annotated")).unwrap();
    gnugo_reads(&sgf_p, a.moves.len());
    if let Ok(o) = std::process::Command::new("pdfinfo").arg(&pdf_p).output() {
        assert!(o.status.success(), "{}", String::from_utf8_lossy(&o.stderr));
    }
    let _ = std::fs::remove_file(sgf_p);
    let _ = std::fs::remove_file(pdf_p);
    let _ = std::fs::remove_dir(&dir);
}

#[test]
fn unanalysed_game_still_has_moves_and_names() {
    let mut g = Game::new_game(&[("SZ", "13")], 0).unwrap();
    for (m, c) in [("D4", Colour::B), ("K10", Colour::W), ("C6", Colour::B), ("K4", Colour::W)] {
        g.play(gtp(m, c), false).unwrap();
    }
    let a = annotated::collect(&g.tree, g.current, ("Player", "Computer"), None, 8);
    assert!(a.moments.is_empty());
    let sgf = annotated::to_sgf(&a, &Ideas::default());
    assert!(sgf.contains("PB[Player]") && sgf.contains("Move 1: Black D4 - 4-4 point (star point)."), "{sgf}");
    assert!(sgf.contains("did not analyse"));
    strict_check(&strict_parse(&sgf).unwrap()[0], 13, true).unwrap();
    let _ = Tree::new();
}

fn gnugo_reads(path: &std::path::Path, moves: usize) {
    use std::io::Write;
    let Ok(mut child) = std::process::Command::new("gnugo")
        .args(["--mode", "gtp", "--level", "0"])
        .stdin(std::process::Stdio::piped())
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::null())
        .spawn()
    else {
        return;
    };
    let cmd = format!("loadsgf {}\nquit\n", path.display());
    child.stdin.as_mut().unwrap().write_all(cmd.as_bytes()).unwrap();
    let out = child.wait_with_output().unwrap();
    let text = String::from_utf8_lossy(&out.stdout);
    let first = text.lines().next().unwrap_or("");
    assert!(first.starts_with("= "), "gnugo loadsgf: {text}");
    let _ = moves;
}

#[test]
fn the_players_own_variations_are_in_the_sgf_and_the_pdf() {
    let (mut g, last) = small_game();
    let path = g.tree.nodes_from_root(last);
    g.set_current_node(path[1]).unwrap();
    let v1 = g.play(gtp("D6", Colour::B), false).unwrap();
    g.tree.nodes[v1].note = "Try the side first".into();
    let v2 = g.play(gtp("E5", Colour::W), false).unwrap();
    let _ = g.play(gtp("C6", Colour::B), false).unwrap();
    g.set_current_node(v2).unwrap();
    let _ = g.play(gtp("F5", Colour::B), false).unwrap();
    g.set_current_node(path[path.len() - 2]).unwrap();
    let _ = g.play(gtp("G3", Colour::W), false).unwrap();
    g.set_current_node(path[path.len() - 2]).unwrap();
    let back = g.play(gtp("H8", Colour::W), false).unwrap();
    g.tree.nodes[back].taken_back = true;
    g.set_current_node(last).unwrap();
    let a = annotated::collect(&g.tree, last, ("B", "W"), Some("W+R"), 8);
    assert_eq!(a.moves.len(), 5, "the game's line is unchanged");
    let idx: Vec<usize> = a.vars.iter().map(|v| v.index).collect();
    assert_eq!(idx, vec![1, 4], "{idx:?}");
    assert_eq!((a.vars[0].nodes, a.vars[0].branches), (4, 2));
    assert_eq!(a.vars[0].line.iter().map(|m| m.gtp()).collect::<Vec<_>>(), vec!["D6", "E5", "C6"]);
    assert!(a.vars[0].notes.iter().any(|n| n.contains("Try the side first")));
    let sgf = annotated::to_sgf(&a, &Ideas::default());
    let trees = strict_parse(&sgf).expect("strict SGF");
    assert_eq!(strict_check(&trees[0], 9, true).unwrap(), 5 + 4 + 8 + 5);
    assert!(!sgf.contains("H8"), "the move taken back is not saved");
    assert!(sgf.contains("Your variation (not played in the game): Black D6"));
    assert!(sgf.contains("Try the side first"));
    let t = parse_sgf(&sgf).unwrap();
    let m1 = t.node(0).children[0];
    let kids: Vec<String> = t.node(m1).children.iter().map(|&c| t.single_move(c).unwrap().unwrap().gtp()).collect();
    assert_eq!(kids, vec!["E5", "D6"]);
    let r = annotated::to_report(&a, &Ideas::default());
    assert_eq!(r.diagrams(), 2 + 2);
    let s = iq_report::check::check(&r.to_bytes()).expect("valid pdf");
    let text: String = (0..s.pages).map(|p| s.page_text(p)).collect();
    assert!(text.contains("Your variations") && text.contains("in place of move 2"), "{text}");
}
