// SPDX-License-Identifier: MPL-2.0

use super::*;
use crate::match_::consts::*;
use crate::match_::core::ix;

pub const STOP_SHOW: f64 = 5.0;

impl Match {
    pub fn stop_(&mut self, what: &str, next: &str) {
        self.stop_what = what.to_string();
        self.stop_next = next.to_string();
        self.stop_at = self.clock;
        self.stop_n += 1;
    }

    pub fn stop_shown(&self) -> Option<(String, String)> {
        if self.stop_what.is_empty() {
            return None;
        }
        let fresh = self.clock - self.stop_at < STOP_SHOW && self.clock >= self.stop_at;
        let paused = !self.practice.is_empty() && self.phase == Phase::GOAL && self.stop_at >= self.phase_start_clock();
        (fresh || paused).then(|| (self.stop_what.clone(), self.stop_next.clone()))
    }

    fn phase_start_clock(&self) -> f64 {
        self.clock - self.phase_time
    }

    pub(crate) fn team_word(&self, t: i64) -> String {
        self.names.get(ix(t, 2)).cloned().unwrap_or_default()
    }

    fn num_of(&self, p: PId) -> i64 {
        self.pl[p].number
    }

    pub fn practice_stop_(&mut self) {
        if self.practice.is_empty() || self.practice == "throw" || self.ttb || self.pr_result.is_empty() {
            return;
        }
        let r = self.pr_result.clone();
        let attacks = ["offence", "leg_cut", "breakaway"].contains(&self.practice.as_str()) || CUT_DRILLS.contains(&self.practice.as_str()) || O_DRILLS.contains(&self.practice.as_str());
        let what = if self.practice == "breakaway" && r.starts_with("CAUGHT UP WITH") {
            format!("Too close: a chaser was within {:.0} m of the receiver at the catch. Play stops (a chain of {}, best {})", BK_CLEAR, self.bk_chain, self.bk_best)
        } else if self.practice == "breakaway" && r.starts_with("GOAL") {
            format!("Goal! Caught in the end zone: play stops (a chain of {} with the goal's {}, best {})", self.bk_chain, BK_GOAL, self.bk_best)
        } else if let Some(x) = r.strip_prefix("TURNOVER: ").or_else(|| r.strip_prefix("STOPPED: ")) {
            if attacks {
                format!("Turnover: {}. Play stops", turnover_words(x))
            } else {
                format!("Stopped: {}. Your defence wins this play", turnover_words(x))
            }
        } else {
            sentence_case(&r)
        };
        let next = self.reset_words();
        self.stop_(&what, &next);
    }

    fn reset_words(&mut self) -> String {
        let t = if self.human_attacks_() { self.human_team.max(0) } else { 1 - self.human_team.max(0) };
        if self.practice == "breakaway" {
            let th = self.teams[ix(t, 2)][1];
            return format!("Next: a new breakaway from the start, {} #{} has the disc", self.team_word(t), self.num_of(th));
        }
        format!("Next: back to the start, {} has the disc", self.team_word(t))
    }

    pub fn reset_stop_(&mut self) {
        if self.practice.is_empty() || self.practice == "throw" || self.ttb {
            return;
        }
        let Some(h) = self.holder else { return };
        let t = self.pl[h].team;
        let what = if self.practice == "breakaway" { "Reset: a new breakaway" } else { "Reset: the next play" };
        let next = format!("{} #{} has the disc at the start", self.team_word(t), self.num_of(h));
        self.stop_(what, &next);
    }

    pub fn goal_stop_(&mut self, p: PId, from: Option<PId>, callahan: bool) {
        let o = self.offence;
        let who = format!("{} #{}", self.team_word(o), self.num_of(p));
        let what = if callahan {
            format!("Callahan! {who} intercepts it in the end zone: a goal. Play stops")
        } else {
            match from {
                Some(f) => format!("Goal! {who} catches it in the end zone (from #{}). Play stops", self.num_of(f)),
                None => format!("Goal! {who} catches it in the end zone. Play stops"),
            }
        };
        let score = format!("{} {} - {} {}", self.team_word(0), self.score[0], self.score[1], self.team_word(1));
        let gt = self.game_to();
        let next = if self.score[0] >= gt || self.score[1] >= gt {
            format!("{score}: game over")
        } else if !self.half_done && maxi(self.score[0], self.score[1]) >= self.half_at() {
            format!("{score}: half time, then the teams change ends")
        } else {
            format!("{score}. Next: {} pulls to {}", self.team_word(o), self.team_word(1 - o))
        };
        self.stop_(&what, &next);
    }

    pub fn turnover_stop_(&mut self, why: &str, what: &str) {
        let to = 1 - self.offence;
        let how = match why {
            "stall" => "Stalled out: the count reached ten before the throw".to_string(),
            "out of bounds" => "Out of bounds".to_string(),
            "caught out of bounds" => "Caught out of bounds".to_string(),
            "on the ground" => "The disc hit the ground".to_string(),
            "dropped" => "Dropped".to_string(),
            _ => sentence_case(&turnover_words(what)),
        };
        let place = match why {
            "out of bounds" | "caught out of bounds" => "brought in where it went out",
            "stall" => "from the thrower's spot",
            _ => "from where it stopped",
        };
        self.stop_(&format!("Turnover: {how}. Play stops"), &format!("Next: {}'s disc, {place}", self.team_word(to)));
    }

    pub fn intercept_stop_(&mut self, p: PId) {
        let t = self.pl[p].team;
        self.stop_(&format!("Intercepted by {} #{}: turnover. Play stops", self.team_word(t), self.num_of(p)), &format!("Next: {}'s disc, from where she caught it", self.team_word(t)));
    }

    pub fn pick_stop_(&mut self, me: PId, at_catch: bool) {
        let n = self.num_of(me);
        let what = if at_catch { format!("Pick! #{n} was screened off her player: play stops at the catch") } else { format!("Pick! #{n} was screened off her player: play stops") };
        self.stop_(&what, &format!("Next: play goes on once #{n} has caught up"));
    }

    pub fn brick_stop_(&mut self) {
        let r = self.offence;
        self.stop_("The pull went out of bounds: a brick. Play stops", &format!("Next: {} puts it in play at the brick mark", self.team_word(r)));
    }
}

fn turnover_words(x: &str) -> String {
    match x {
        "stall" => "stalled out".into(),
        "dropped" => "dropped".into(),
        "on the ground" => "the disc hit the ground".into(),
        "block" | "hand block" | "cup block" => format!("a {x}"),
        _ => x.to_string(),
    }
}

fn sentence_case(s: &str) -> String {
    let mut out: Vec<String> = vec![];
    let mut caps = true;
    for (k, w) in s.split(' ').enumerate() {
        let letters: Vec<char> = w.chars().filter(|c| c.is_alphabetic()).collect();
        if caps && !letters.is_empty() && letters.iter().all(|c| c.is_uppercase()) && (letters.len() >= 2 || k == 0) {
            let low = w.to_lowercase();
            out.push(if k == 0 { upper_first(&low) } else { low });
        } else {
            caps = false;
            out.push(if k == 0 { upper_first(w) } else { w.to_string() });
        }
    }
    out.join(" ")
}

fn upper_first(w: &str) -> String {
    let mut ch = w.chars();
    ch.next().map(|c| c.to_uppercase().collect::<String>() + ch.as_str()).unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn words() {
        assert_eq!(sentence_case("HELD: no ground in 10 s"), "Held: no ground in 10 s");
        assert_eq!(sentence_case("CAUGHT on the under; no continuation thrown"), "Caught on the under; no continuation thrown");
        assert_eq!(sentence_case("THE CUP HOLDS: no pop in 8 s"), "The cup holds: no pop in 8 s");
        assert_eq!(sentence_case("#7 drops it"), "#7 drops it");
        assert_eq!(turnover_words("block"), "a block");
    }
}
