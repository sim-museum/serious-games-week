// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use crate::fen::{START_FEN, from_fen, to_fen, uci_of};
use crate::kansas_core::{cap, find, motif};
use crate::rules::*;
use iq_engine::UciProc;
use serde_json::{Value, json};

pub const MISSED: i32 = 100;
pub const LOSS: i32 = 50;
pub const TRAP: i32 = 100;
pub const SC_DEPTH: usize = 8;

pub fn piece_name(k: char) -> Option<&'static str> {
    Some(match k {
        'p' => "pawn",
        'n' => "knight",
        'b' => "bishop",
        'r' => "rook",
        'q' => "queen",
        _ => return None,
    })
}

fn kind_name(k: Kind) -> &'static str {
    piece_name(k.ch()).expect("not a king")
}

pub fn motif_text(m: &str) -> &'static str {
    match m {
        "promotion" => "the pawn takes its own {victim} on its way to promotion",
        "escape" => "the king escapes check by taking its own {victim}",
        "king-walk" => "the king walks forward by taking its own {victim}",
        "king-other" => "the king makes room by taking its own {victim}",
        "check" => "the {piece} takes its own {victim} and gives check",
        "attack" => "the {piece} takes its own {victim} and opens a line at the enemy king",
        "activation" => "the {piece} takes its own {victim} and gets into play",
        "reposition" => "the {piece} takes its own {victim} to reach that square",
        _ => panic!("unknown motif {m}"),
    }
}

pub fn phrase(m: &str, piece: char, victim: char) -> String {
    motif_text(m).replace("{piece}", piece_name(piece).unwrap_or("king")).replace("{victim}", piece_name(victim).expect("victim"))
}

fn capitalize(s: &str) -> String {
    let mut c = s.chars();
    match c.next() {
        Some(f) => f.to_uppercase().collect::<String>() + &c.as_str().to_lowercase(),
        None => String::new(),
    }
}

pub struct RuleSwitch {
    pub nodes: u32,
    on: UciProc,
    off: UciProc,
}

pub type Search = (Option<String>, i32, Vec<String>);

impl RuleSwitch {
    pub fn new(binary: &str, variants: &str, nodes: u32, env: &[(String, String)]) -> Result<RuleSwitch, String> {
        let mut spawn = |variant: &str| -> Result<UciProc, String> {
            let mut p = UciProc::spawn(binary, &[], env).map_err(|e| e.to_string())?;
            for c in [
                "uci".to_string(),
                format!("setoption name VariantPath value {variants}"),
                format!("setoption name UCI_Variant value {variant}"),
                "setoption name Threads value 1".to_string(),
                "setoption name Hash value 32".to_string(),
            ] {
                p.send(&c).map_err(|e| e.to_string())?;
            }
            Ok(p)
        };
        let on = spawn("kramnik")?;
        let off = spawn("kramniknosc")?;
        Ok(RuleSwitch { nodes, on, off })
    }

    pub fn search(&mut self, rules: &str, fen: &str, searchmoves: Option<&[String]>) -> Result<Search, String> {
        let p = if rules == "on" { &mut self.on } else { &mut self.off };
        let sm = searchmoves.map(|s| format!(" searchmoves {}", s.join(" "))).unwrap_or_default();
        let e = |x: std::io::Error| x.to_string();
        p.send(&format!("position fen {fen}")).map_err(e)?;
        p.send(&format!("go nodes {}{sm}", self.nodes)).map_err(e)?;
        let (mut score, mut pv) = (0, vec![]);
        while let Some(line) = p.read_line() {
            if line.starts_with("info") && line.contains(" score ") && line.contains(" pv ") {
                let t: Vec<&str> = line.split_whitespace().collect();
                let k = t.iter().position(|x| *x == "score").unwrap();
                let n: i32 = t[k + 2].parse().unwrap_or(0);
                score = if t[k + 1] == "cp" { n } else { (100000 - n.abs()) * if n > 0 { 1 } else { -1 } };
                let j = t.iter().position(|x| *x == "pv").unwrap();
                pv = t[j + 1..].iter().map(|s| s.to_string()).collect();
            } else if line.starts_with("bestmove") {
                let best = line.split_whitespace().nth(1).unwrap_or("");
                return Ok((if best == "(none)" || best == "0000" { None } else { Some(best.to_string()) }, score, pv));
            }
        }
        Err("engine ended".into())
    }

    pub fn close(&mut self) {
        self.on.quit(3);
        self.off.quit(3);
    }
}

fn advance(b: &Board, turn: Color, m: &Move) -> (Board, Option<u8>, Color) {
    (apply_move(b, m), ep_after(m), turn.opp())
}

pub fn san_line(b: &Board, turn: Color, ep: Option<u8>, pv: &[String], n: usize) -> String {
    let (mut b, mut turn, mut ep) = (*b, turn, ep);
    let mut out = vec![];
    for u in pv.iter().take(n) {
        let Some(m) = find(&b, turn, ep, u) else { break };
        let mut s = san_of(&b, &m, ep);
        if m.kind == MoveKind::SelfCap {
            s.push_str(&format!(" (takes its own {})", kind_name(b[m.to as usize].unwrap().kind)));
        }
        out.push(s);
        (b, ep, turn) = advance(&b, turn, &m);
    }
    out.join(", ")
}

pub fn sc_line(b: &Board, turn: Color, ep: Option<u8>, pv: &[String], n: usize) -> Option<String> {
    let (mut bb, mut tt, mut ee) = (*b, turn, ep);
    for (k, u) in pv.iter().take(n).enumerate() {
        let m = find(&bb, tt, ee, u)?;
        if m.kind == MoveKind::SelfCap {
            return Some(san_line(b, turn, ep, pv, k + 1));
        }
        (bb, ee, tt) = advance(&bb, tt, &m);
    }
    None
}

#[derive(Clone, Debug, PartialEq)]
pub struct Moment {
    pub ply: usize,
    pub side: Color,
    pub kind: &'static str,
    pub san: String,
    pub fen: String,
    pub best_uci: String,
    pub motif: Option<&'static str>,
    pub loss: i32,
    pub piece: Option<char>,
    pub victim: Option<char>,
    pub best: Option<String>,
    pub gain: Option<i32>,
    pub why: Option<String>,
    pub off: Option<String>,
}

impl Moment {
    pub fn from_json(v: &Value) -> Option<Moment> {
        let st = |k: &str| v.get(k).and_then(Value::as_str).map(String::from);
        let kind = ["played", "missed", "trap", "spotted"].into_iter().find(|k| Some(*k) == v.get("kind").and_then(Value::as_str))?;
        let motif = v.get("motif").and_then(Value::as_str).and_then(|m| ["promotion", "escape", "king-walk", "king-other", "check", "attack", "activation", "reposition"].into_iter().find(|x| *x == m));
        let ch = |k: &str| st(k).and_then(|x| x.chars().next());
        Some(Moment {
            ply: v.get("ply")?.as_u64()? as usize,
            side: if v.get("side")?.as_str()? == "w" { Color::W } else { Color::B },
            kind,
            san: st("san")?,
            fen: st("fen")?,
            best_uci: st("best_uci")?,
            motif,
            loss: v.get("loss").and_then(Value::as_i64).unwrap_or(0) as i32,
            piece: ch("piece"),
            victim: ch("victim"),
            best: st("best"),
            gain: v.get("gain").and_then(Value::as_i64).map(|g| g as i32),
            why: st("why"),
            off: st("off"),
        })
    }

    pub fn to_json(&self) -> Value {
        let mut m = serde_json::Map::new();
        m.insert("ply".into(), json!(self.ply));
        m.insert("side".into(), json!(self.side.ch().to_string()));
        m.insert("san".into(), json!(self.san));
        m.insert("fen".into(), json!(self.fen));
        m.insert("best_uci".into(), json!(self.best_uci));
        m.insert("kind".into(), json!(self.kind));
        m.insert("loss".into(), json!(self.loss));
        if let Some(x) = self.motif {
            m.insert("motif".into(), json!(x));
        }
        if let Some(x) = self.piece {
            m.insert("piece".into(), json!(x.to_string()));
        }
        if let Some(x) = self.victim {
            m.insert("victim".into(), json!(x.to_string()));
        }
        if let Some(x) = &self.best {
            m.insert("best".into(), json!(x));
        }
        if let Some(x) = self.gain {
            m.insert("gain".into(), json!(x));
        }
        if let Some(x) = &self.why {
            m.insert("why".into(), json!(x));
        }
        if let Some(x) = &self.off {
            m.insert("off".into(), json!(x));
        }
        Value::Object(m)
    }
}

pub fn moments(
    uci_moves: &[String],
    rs: &mut RuleSwitch,
    start: &str,
    mut cancel: Option<&mut dyn FnMut() -> bool>,
    mut progress: Option<&mut dyn FnMut(usize, usize)>,
) -> Result<Option<Vec<Moment>>, String> {
    let (mut b, mut turn, mut ep, mut half, mut full) = from_fen(start)?;
    let mut out = vec![];
    for (i, u) in uci_moves.iter().enumerate() {
        if let Some(c) = cancel.as_mut() {
            if c() {
                return Ok(None);
            }
        }
        let m = find(&b, turn, ep, u).ok_or_else(|| format!("illegal move {u}"))?;
        let fen = to_fen(&b, turn, ep, half, full);
        let san = san_of(&b, &m, ep);
        let (best, s_on, _) = rs.search("on", &fen, None)?;
        if let Some(best) = best {
            let loss = if *u == best { 0 } else { cap(s_on) - cap(rs.search("on", &fen, Some(&[u.clone()]))?.1) };
            let bm = find(&b, turn, ep, &best);
            let base = Moment { ply: i, side: turn, kind: "", san: san.clone(), fen: fen.clone(), best_uci: best.clone(), motif: None, loss, piece: None, victim: None, best: None, gain: None, why: None, off: None };
            if m.kind == MoveKind::SelfCap {
                out.push(Moment { kind: "played", motif: Some(motif(&b, turn, ep, &m)), piece: Some(b[m.frm as usize].unwrap().kind.ch()), victim: Some(b[m.to as usize].unwrap().kind.ch()), ..base });
            } else if let Some(bm) = bm {
                let (off, s_off, _) = rs.search("off", &fen, None)?;
                let om = off.as_ref().and_then(|o| find(&b, turn, ep, o));
                if bm.kind == MoveKind::SelfCap {
                    let gain = cap(s_on) - cap(s_off);
                    if gain >= MISSED && loss >= LOSS {
                        out.push(Moment {
                            kind: "missed",
                            best: Some(san_of(&b, &bm, ep)),
                            motif: Some(motif(&b, turn, ep, &bm)),
                            gain: Some(gain),
                            piece: Some(b[bm.frm as usize].unwrap().kind.ch()),
                            victim: Some(b[bm.to as usize].unwrap().kind.ch()),
                            ..base
                        });
                    }
                } else if let (Some(om), Some(off)) = (om, off.as_ref()) {
                    if *off != best {
                        let nb = apply_move(&b, &om);
                        let after = to_fen(&nb, turn.opp(), ep_after(&om), 0, full + (turn == Color::B) as u32);
                        if u == off && loss >= TRAP {
                            let pv = rs.search("on", &after, None)?.2;
                            if let Some(why) = sc_line(&nb, turn.opp(), ep_after(&om), &pv, SC_DEPTH) {
                                out.push(Moment { kind: "trap", best: Some(san_of(&b, &bm, ep)), why: Some(why), ..base });
                            }
                        } else if *u == best {
                            let off_loss = cap(s_on) - cap(rs.search("on", &fen, Some(&[off.clone()]))?.1);
                            if off_loss >= TRAP {
                                let pv = rs.search("on", &after, None)?.2;
                                if let Some(why) = sc_line(&nb, turn.opp(), ep_after(&om), &pv, SC_DEPTH) {
                                    out.push(Moment { kind: "spotted", off: Some(san_of(&b, &om, ep)), loss: off_loss, why: Some(why), ..base });
                                }
                            }
                        }
                    }
                }
            }
        }
        let pawn = b[m.frm as usize].map_or(false, |p| p.kind == Kind::P);
        half = if pawn || m.kind != MoveKind::Move { 0 } else { half + 1 };
        full += (turn == Color::B) as u32;
        (b, ep, turn) = advance(&b, turn, &m);
        if let Some(p) = progress.as_mut() {
            p(i + 1, uci_moves.len());
        }
    }
    Ok(Some(out))
}

pub fn moments_from_start(uci_moves: &[String], rs: &mut RuleSwitch) -> Result<Option<Vec<Moment>>, String> {
    moments(uci_moves, rs, START_FEN, None, None)
}

pub fn describe(mo: &Moment) -> String {
    describe_with_unit(mo, "")
}

pub fn describe_with_unit(mo: &Moment, unit: &str) -> String {
    let num = format!("{}{}", mo.ply / 2 + 1, if mo.side == Color::W { "." } else { "..." });
    let loss = mo.loss as f64 / 100.0;
    match mo.kind {
        "played" => format!(
            "{num}{}: {}.{}",
            mo.san,
            capitalize(&phrase(mo.motif.unwrap(), mo.piece.unwrap(), mo.victim.unwrap())),
            if mo.loss >= 100 { format!(" It cost {loss:.1}{unit}.") } else { String::new() }
        ),
        "missed" => format!("{num}{}: missed {}!, where {}; worth {loss:.1}{unit} more.", mo.san, mo.best.as_ref().unwrap(), phrase(mo.motif.unwrap(), mo.piece.unwrap(), mo.victim.unwrap())),
        "trap" => format!("{num}{}: the best move in ordinary chess, but not here (-{loss:.1}{unit}): {}. Better was {}.", mo.san, mo.why.as_ref().unwrap(), mo.best.as_ref().unwrap()),
        _ => format!("{num}{}: well spotted. The ordinary-chess move {} fails here to {}.", mo.san, mo.off.as_ref().unwrap(), mo.why.as_ref().unwrap()),
    }
}

pub fn coach(fen: &str, rs: &mut RuleSwitch) -> Result<Option<(&'static str, String)>, String> {
    let (b, turn, ep, _half, full) = from_fen(fen)?;
    let (best, s_on, _) = rs.search("on", fen, None)?;
    let bm = best.as_ref().and_then(|u| find(&b, turn, ep, u));
    let (Some(best), Some(bm)) = (best, bm) else { return Ok(None) };
    let (off, s_off, _) = rs.search("off", fen, None)?;
    if bm.kind == MoveKind::SelfCap {
        if cap(s_on) - cap(s_off) >= MISSED {
            let who = piece_name(b[bm.frm as usize].unwrap().kind.ch()).unwrap_or("king");
            return Ok(Some(("chance", format!("There is a strong self-capture here. Look at what your {who} could take of its own."))));
        }
        return Ok(None);
    }
    let om = off.as_ref().and_then(|o| find(&b, turn, ep, o));
    let (Some(om), Some(off)) = (om, off) else { return Ok(None) };
    if off == best {
        return Ok(None);
    }
    if cap(s_on) - cap(rs.search("on", fen, Some(&[off.clone()]))?.1) < TRAP {
        return Ok(None);
    }
    let nb = apply_move(&b, &om);
    let pv = rs.search("on", &to_fen(&nb, turn.opp(), ep_after(&om), 0, full + (turn == Color::B) as u32), None)?.2;
    if sc_line(&nb, turn.opp(), ep_after(&om), &pv, SC_DEPTH).is_none() {
        return Ok(None);
    }
    Ok(Some(("warning", format!("Careful: {}, the natural move in ordinary chess, fails here to a self-capture.", san_of(&b, &om, ep)))))
}

pub fn uci(m: &Move) -> String {
    uci_of(m)
}
