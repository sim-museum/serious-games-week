// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Score {
    Cp(i32),
    Mate(i32),
}

pub fn score_cp(s: Score) -> i32 {
    match s {
        Score::Cp(c) => c,
        Score::Mate(n) => (100000 - n.abs()) * if n > 0 { 1 } else { -1 },
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Info {
    pub multipv: Option<u32>,
    pub depth: Option<u32>,
    pub score: Score,
    pub pv: Vec<String>,
}

fn after(t: &[&str], key: &str) -> Option<usize> {
    t.iter().position(|x| *x == key)
}

pub fn parse_info(line: &str) -> Option<Info> {
    if !line.starts_with("info") || !line.contains(" pv ") || !line.contains(" score ") {
        return None;
    }
    let t: Vec<&str> = line.split_whitespace().collect();
    let s = after(&t, "score")?;
    let v: i32 = t.get(s + 2)?.parse().ok()?;
    let score = if t[s + 1] == "cp" { Score::Cp(v) } else { Score::Mate(v) };
    let num = |k: &str| after(&t, k).and_then(|i| t.get(i + 1)).and_then(|x| x.parse::<u32>().ok());
    let p = after(&t, "pv")?;
    Some(Info {
        multipv: if line.contains(" multipv ") { num("multipv") } else { None },
        depth: num("depth"),
        score,
        pv: t[p + 1..].iter().map(|x| x.to_string()).collect(),
    })
}

pub fn parse_bestmove(line: &str) -> Option<String> {
    if !line.starts_with("bestmove") {
        return None;
    }
    Some(line.split_whitespace().nth(1).unwrap_or("").to_string())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn parses() {
        let i = parse_info("info depth 9 seldepth 12 multipv 2 score cp -31 nodes 100 pv e2e4 e7e5").unwrap();
        assert_eq!((i.multipv, i.depth, i.score), (Some(2), Some(9), Score::Cp(-31)));
        assert_eq!(i.pv, vec!["e2e4", "e7e5"]);
        let m = parse_info("info multipv 1 score mate -3 pv a1a2").unwrap();
        assert_eq!(score_cp(m.score), -(100000 - 3));
        assert!(parse_info("info string hello").is_none());
        assert_eq!(parse_bestmove("bestmove (none)").as_deref(), Some("(none)"));
    }
}
