// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use crate::match_report::PlayerStats;
use iq_llm::{AnalysisRequest, Question, Transcript};
use serde_json::{json, Value};

const ROLE: &str = "You describe the players of one finished poker match to a 12-year-old. For each player write ONE \
short sentence that starts with the player's name and gives a simple, friendly picture of how they played (an animal, \
a machine, a sport, a weather, a game in the school yard), true to their numbers below: loose players play many \
hands, tight players few; aggressive players bet and raise, passive players call; big winners and big losers differ. \
Use plain words a 12-year-old knows. Never use a number, another player's name, a real person, a brand, a place or a \
team; never mock or insult anyone. Example: \"Aggro Angela is a bulldozer: big losses, bigger wins.\"";

const UNKIND: [&str; 22] = [
    "stupid", "idiot", "dumb", "moron", "fool", "foolish", "loser", "pathetic", "worthless", "useless", "ugly", "hate", "trash", "garbage", "clown", "coward", "cowardly",
    "lazy", "fat", "weak-minded", "brainless", "sucker",
];

pub fn request(stats: &[PlayerStats]) -> Option<AnalysisRequest> {
    if stats.is_empty() {
        return None;
    }
    let mut t = Transcript::new("Texas hold'em, no limit: one match", "the players' statistics over the whole match (computed, exact)");
    for p in stats {
        let pct = |v: Option<f64>| v.map(|x| format!("{x:.0}%")).unwrap_or_else(|| "-".into());
        let af = match p.aggression() {
            None => "-".to_string(),
            Some(a) if a.is_infinite() => "only bets and raises after the flop, never a call".into(),
            Some(a) => format!("{a:.1}"),
        };
        let facts = [
            ("who", if p.human { "a person".to_string() } else { "a computer player".to_string() }),
            ("hands dealt", p.hands.to_string()),
            ("plays a hand before the flop (VPIP)", pct(p.vpip_pct())),
            ("raises before the flop (PFR)", pct(p.pfr_pct())),
            ("aggression after the flop (bets and raises per call)", af),
            ("folds when bet into after the flop", pct(crate::match_report::pct(p.folds_to_bets, p.faced_bets))),
            ("showdowns reached / won", format!("{} / {}", p.showdowns, p.showdowns_won)),
            ("biggest pot won", format!("${}", p.biggest_pot_won)),
            ("biggest loss in one hand", format!("${}", p.biggest_loss)),
            ("chips won or lost over the match", format!("{:+}", p.net)),
        ];
        let fr: Vec<(&str, &str)> = facts.iter().map(|(a, b)| (*a, b.as_str())).collect();
        t.event(p.name.clone(), &fr);
    }
    let qs: Vec<Question> = stats
        .iter()
        .enumerate()
        .map(|(i, p)| {
            Question::new(
                format!("p{}", i + 1),
                format!("One sentence about {} (event {}): it starts with \"{}\", is kind, has no number and fits their statistics.", p.name, i + 1, p.name),
                json!({"type": "string"}),
            )
            .about(&[i + 1])
        })
        .collect();
    Some(AnalysisRequest::new(ROLE, t, qs))
}

pub fn checked(stats: &[PlayerStats], answer: &Value) -> Vec<(String, String)> {
    let names: Vec<String> = stats.iter().map(|p| p.name.clone()).collect();
    stats
        .iter()
        .enumerate()
        .filter_map(|(i, p)| {
            let s = answer.get(format!("p{}", i + 1))?.as_str()?;
            let others: Vec<String> = names.iter().filter(|n| **n != p.name).cloned().collect();
            check_sentence(&p.name, &others, s).map(|s| (p.name.clone(), s))
        })
        .collect()
}

pub fn check_sentence(name: &str, others: &[String], s: &str) -> Option<String> {
    let s = s.trim().trim_matches(|c| c == '"' || c == '\u{201c}' || c == '\u{201d}').trim();
    if s.is_empty() || s.contains('\n') || s.chars().count() > 220 || s.split_whitespace().count() > 30 {
        return None;
    }
    if !s.starts_with(name) {
        return None;
    }
    let ends = ['.', '!'];
    let last = s.chars().last()?;
    if !ends.contains(&last) {
        return None;
    }
    let body = &s[..s.len() - last.len_utf8()];
    if body.contains(['.', '!', '?', ';']) {
        return None;
    }
    if s.chars().any(|c| c.is_ascii_digit()) {
        return None;
    }
    let rest = &s[name.len()..];
    let words: Vec<String> = rest.split(|c: char| !c.is_alphanumeric() && c != '-' && c != '\'').filter(|w| !w.is_empty()).map(String::from).collect();
    const NUMBERS: [&str; 14] = ["one", "two", "three", "four", "five", "six", "seven", "eight", "nine", "ten", "hundred", "thousand", "percent", "dollars"];
    for w in &words {
        let lower = w.to_lowercase();
        if UNKIND.contains(&lower.as_str()) || NUMBERS.contains(&lower.as_str()) {
            return None;
        }
        if w.chars().next().is_some_and(|c| c.is_uppercase()) && w != "I" {
            return None;
        }
    }
    if others.iter().any(|o| !o.is_empty() && s.contains(o.as_str())) {
        return None;
    }
    Some(s.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sentences_are_checked() {
        let others = vec!["Fluid Fiona".to_string()];
        let ok = |s: &str| check_sentence("Aggro Angela", &others, s);
        assert_eq!(ok("Aggro Angela is a bulldozer: big losses, bigger wins.").as_deref(), Some("Aggro Angela is a bulldozer: big losses, bigger wins."));
        assert!(ok("\"Aggro Angela is a bulldozer: big losses, bigger wins.\"").is_some());
        assert!(ok("Aggro Angela is a bulldozer. She wins.").is_none(), "two sentences");
        assert!(ok("Aggro Angela won 300 chips like a bulldozer.").is_none(), "a number");
        assert!(ok("Aggro Angela won three pots like a bulldozer.").is_none(), "a number word");
        assert!(ok("Aggro Angela pushes harder than Fluid Fiona.").is_none(), "another player");
        assert!(ok("Aggro Angela plays like Batman on a skateboard.").is_none(), "a proper name");
        assert!(ok("Aggro Angela is a clown with chips.").is_none(), "unkind");
        assert!(ok("She is a bulldozer.").is_none(), "not starting with the name");
        assert!(ok("Aggro Angela is a bulldozer").is_none(), "no end mark");
    }
}
