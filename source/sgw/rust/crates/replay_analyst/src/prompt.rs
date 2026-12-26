// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use crate::culture;
use crate::facts;
use iq_books::reference;
use serde_json::{json, Value};

pub const PROMPT_VERSION: &str = "ra-3";

pub const SYSTEM: &str = "You are an air-combat analyst writing a post-flight debrief for a keen amateur who flies a Battle of Britain flight simulator. \
Rules. (1) Use ONLY facts that appear in the FACTS section. Never invent a time, number, range, aircraft, name or event. \
(2) Where the facts say UNKNOWN or the recording does not show something, say so; do not fill the gap. \
(3) Anything you infer beyond the facts must be labelled as a guess (\"probably\", \"my guess\"). \
(4) Cite phase ids (P1, P2 ...), shot ids (S1 ...), aircraft ids and times when you describe events; distances are metres, times seconds, angles degrees. \
(5) Write plain international English with the usual air-combat terms of art (merge, energy, angle-off, overshoot, extend, break). Explain a rare term in half a sentence. No idioms from one country. \
(6) Use the FRAMEWORK, and the REFERENCE sections where they fit, to explain why the fight went as it did; they are general knowledge, never facts about this fight. Use the CULTURE section only where an entry truly fits this fight; if none fits, make no cultural reference. \
(7) Reply with one JSON object only.";

pub fn schema() -> Value {
    let strings = json!({"type": "array", "items": {"type": "string"}});
    json!({
        "type": "object",
        "required": ["what_happened", "decisive_moment", "did_well", "practise", "closing", "cannot_tell"],
        "properties": {
            "what_happened": {"type": "string"},
            "decisive_moment": {
                "type": "object",
                "required": ["moment", "first_error", "cause_chain", "root_cause"],
                "properties": {
                    "moment": {"type": "string"},
                    "phase_id": {"type": "string"},
                    "first_error": {"type": "string"},
                    "cause_chain": strings,
                    "root_cause": {"type": "string"}
                }
            },
            "did_well": {"type": "array", "items": {
                "type": "object", "required": ["side", "points"],
                "properties": {"side": {"type": "string"}, "points": strings}}},
            "practise": strings,
            "closing": {"type": "object", "required": ["remark"],
                "properties": {"remark": {"type": "string"}, "references": strings}},
            "cannot_tell": {"type": "string"}
        }
    })
}

pub fn extra_validate(v: &Value) -> Result<(), String> {
    for k in ["what_happened", "cannot_tell"] {
        if v.get(k).and_then(|x| x.as_str()).is_none_or(|s| s.trim().is_empty()) {
            return Err(format!("{k} must be a non-empty string"));
        }
    }
    let n = v.get("practise").and_then(|p| p.as_array()).map(|a| a.len()).unwrap_or(0);
    if n != 3 {
        return Err(format!("practise must contain exactly 3 items, it has {n}"));
    }
    let r = v.pointer("/closing/references").and_then(|p| p.as_array()).map(|a| a.len()).unwrap_or(0);
    if r > 2 {
        return Err(format!("closing.references may hold at most 2 items, it has {r}"));
    }
    Ok(())
}

pub const QUESTIONS: &str = "Answer these as the JSON object described below (key in brackets).\n\
(a) [what_happened] What happened, in 5 to 8 sentences, with times and phase ids.\n\
(b) [decisive_moment] The decisive moment: moment (with time and phase id), first_error (the first real error, not the last), \
cause_chain (short steps from the first error to the outcome), root_cause (one habit, missing knowledge or misjudged resource, not another event). If the facts show no clear error, say so.\n\
(c) [did_well] What each side did well: one entry per side, one to three points each, only things the facts support.\n\
(d) [practise] Exactly three concrete things for the player to practise, each tied to a trigger (\"when I am below the opponent at the merge, I ...\").\n\
(e) [closing] A short atmospheric closing remark that ties ONE cultural reference from the CULTURE section to this fight; at most 2 references (list their names in references), tied to the facts, never an invented quote. If nothing in the CULTURE section fits, write a plain closing remark with an empty references list.\n\
(f) [cannot_tell] One line: what the recording cannot tell us (for example what the pilots saw, radio calls, fuel, damage not recorded). Base it on the UNKNOWN items and flags.";

pub struct Parts {
    pub system: String,
    pub user: String,
    pub schema: Value,
    pub culture_used: Vec<String>,
    pub sections: Vec<String>,
    pub cut: Vec<String>,
}

pub const REFERENCE_CAP_TOKENS: usize = 3000;

pub fn reference_keys(f: &Value) -> Vec<String> {
    let tags = facts::situation_tags(f);
    let has = |t: &str| tags.iter().any(|x| x == t);
    let mut keys: Vec<&str> = vec![];
    let mut add = |k: &'static str| {
        if !keys.contains(&k) {
            keys.push(k);
        }
    };
    if has("intercept") || has("bomber") {
        add("Bomber interception");
    }
    if has("escort") {
        add("Escort and fighter-bombers");
    }
    if has("low energy") || has("energy") {
        add("Energy");
    }
    if has("turn fight") {
        add("Turning");
    }
    if has("merge") {
        add("Basic manoeuvres");
    }
    let shots = f.get("shots").and_then(|x| x.as_array()).is_some_and(|a| !a.is_empty());
    if has("missed deflection") || shots {
        add("Gunnery");
    }
    if has("surprise") || has("awareness") {
        add("Awareness");
    }
    if has("formation break") || has("wingman") {
        add("Formations");
    }
    if has("kill") {
        add("Engage and disengage");
    }
    let sides = facts::sides(f);
    let game = f.pointer("/recording/game").and_then(|x| x.as_str()).unwrap_or("");
    if game == "bob" || sides.iter().any(|s| s == "RAF" || s == "Luftwaffe") {
        add("Aircraft types: Battle of Britain");
    }
    if game == "ma" || sides.iter().any(|s| s == "Blue" || s == "Red") {
        add("Aircraft types: jet war");
    }
    add("Reading telemetry");
    keys.into_iter().map(String::from).collect()
}

fn culture_block(entries: &[&culture::Entry]) -> String {
    if entries.is_empty() {
        return "(no entry fits this fight: make no cultural reference)".into();
    }
    let mut s = String::from("Entries you may draw ONE or TWO references from; use one only if it truly fits the facts above; do not quote beyond what is written here.\n");
    for e in entries {
        s.push_str(&format!("- {}\n", e.text));
    }
    s.trim_end().to_string()
}

fn reference_block(refs: &[&reference::Section]) -> String {
    if refs.is_empty() {
        return "(no reference section picked for this fight)".into();
    }
    let texts: Vec<&str> = reference::in_document_order(refs).iter().map(|r| r.text.trim()).collect();
    texts.join("\n\n")
}

fn assemble(facts_text: &str, framework: &str, reference: &str, culture: &str) -> String {
    format!(
        "## 1. FACTS\n{facts_text}\n\n## 2. FRAMEWORK\n{framework}\n\n## 3. REFERENCE (the sections that fit this fight)\n{reference}\n\n## 4. CULTURE\n{culture}\n\n## 5. QUESTIONS\n{QUESTIONS}"
    )
}

fn cut_framework(fw: &str) -> Option<String> {
    let mut parts: Vec<&str> = fw.split("\n## ").collect();
    if parts.len() <= 2 {
        return None;
    }
    parts.pop();
    Some(parts.join("\n## ") + "\n[later framework sections omitted: short form]")
}

pub fn build(f: &Value, framework: &str, culture_md: Option<&str>, recent: &[String], budget_chars: usize) -> Parts {
    build_with_reference(f, framework, "", culture_md, recent, budget_chars, iq_books::chars_for_tokens(REFERENCE_CAP_TOKENS))
}

pub fn build_with_reference(
    f: &Value,
    framework: &str,
    reference_md: &str,
    culture_md: Option<&str>,
    recent: &[String],
    budget_chars: usize,
    reference_chars: usize,
) -> Parts {
    let r = facts::render(f);
    let entries = culture_md.map(culture::parse).unwrap_or_default();
    let mut chosen: Vec<&culture::Entry> =
        culture::select(&entries, &facts::sides(f), &facts::aircraft(f), &facts::situation_tags(f), recent, 6);
    let sections = reference::parse(reference_md);
    let mut refs = reference::pick(&sections, &reference_keys(f), reference_chars);
    let book_max = iq_books::background_share(budget_chars);
    let schema = schema();
    let overhead = SYSTEM.len() + schema.to_string().len() * 2 + 400;
    let mut cut: Vec<String> = Vec::new();
    let note = |c: &mut Vec<String>, what: &str| {
        if !c.iter().any(|x| x == what) {
            c.push(what.to_string());
        }
    };
    let mut fw = framework.to_string();
    let mut with_tel = true;
    let mut user;
    loop {
        let (rb, cb) = (reference_block(&refs), culture_block(&chosen));
        let book_len = fw.len() + rb.len() + cb.len();
        user = assemble(&r.text(with_tel), &fw, &rb, &cb);
        let too_long = user.len() + overhead > budget_chars;
        if !too_long && book_len <= book_max {
            break;
        }
        if too_long && with_tel && !r.telemetry.is_empty() {
            with_tel = false;
            note(&mut cut, "telemetry");
        } else if !refs.is_empty() {
            refs.pop();
            note(&mut cut, "reference sections");
        } else if let Some(c) = cut_framework(&fw) {
            fw = c;
            note(&mut cut, "framework sections");
        } else if !chosen.is_empty() {
            chosen.pop();
            note(&mut cut, "culture");
        } else {
            break;
        }
    }
    Parts {
        system: SYSTEM.to_string(),
        user,
        schema,
        culture_used: chosen.iter().map(|e| e.name.clone()).collect(),
        sections: reference::in_document_order(&refs).iter().map(|s| s.heading.clone()).collect(),
        cut,
    }
}
