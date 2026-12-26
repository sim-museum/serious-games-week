// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
pub mod cache;
pub mod culture;
pub mod reference;

use std::path::{Path, PathBuf};

pub const DIR_ENV: &str = "SGW_BOOKS_DIR";

#[derive(Debug, Clone, PartialEq)]
pub struct Book {
    pub topic: String,
    pub dir: PathBuf,
    pub framework: String,
    pub reference: String,
    pub culture: String,
}

impl Book {
    pub fn load(topic: &str, dir: &Path) -> Option<Book> {
        let framework = std::fs::read_to_string(dir.join("framework.md")).ok().filter(|s| !s.trim().is_empty())?;
        let reference = std::fs::read_to_string(dir.join("reference.md")).unwrap_or_default();
        let culture = std::fs::read_to_string(dir.join("culture.md")).unwrap_or_default();
        Some(Book { topic: topic.to_string(), dir: dir.to_path_buf(), framework, reference, culture })
    }

    pub fn for_topic(topic: &str) -> Option<Book> {
        Book::load(topic, &data_dir(topic))
    }

    pub fn hash(&self) -> String {
        cache::hash_parts(&[&self.framework, &self.reference, &self.culture])
    }
}

pub fn data_dir(topic: &str) -> PathBuf {
    let exe = std::env::current_exe().ok().and_then(|p| p.parent().map(Path::to_path_buf));
    data_dir_with(topic, &|k| std::env::var(k).ok(), exe.as_deref())
}

pub fn data_dir_with(topic: &str, env: &dyn Fn(&str) -> Option<String>, exe_dir: Option<&Path>) -> PathBuf {
    if let Some(d) = env(DIR_ENV).filter(|v| !v.is_empty()) {
        return PathBuf::from(d).join(topic);
    }
    let exe = exe_dir.map(Path::to_path_buf).unwrap_or_default();
    let cands = [
        exe.join("data/books").join(topic),
        exe.join("../data/books").join(topic),
        exe.join("../share/sgw/books").join(topic),
    ];
    cands.iter().find(|c| c.join("framework.md").is_file()).cloned().unwrap_or_else(|| cands[0].clone())
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct Situation {
    pub reference: Vec<String>,
    pub tags: Vec<String>,
}

impl Situation {
    pub fn reference(mut self, key: &str) -> Self {
        if !self.reference.iter().any(|k| k == key) {
            self.reference.push(key.to_string());
        }
        self
    }
    pub fn tag(mut self, t: &str) -> Self {
        let t = t.to_lowercase();
        if !self.tags.contains(&t) {
            self.tags.push(t);
        }
        self
    }
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct Background {
    pub text: String,
    pub sections: Vec<String>,
    pub culture_used: Vec<String>,
    pub tags_matched: Vec<String>,
    pub cut: Vec<String>,
}

pub const CULTURE_MAX: usize = 2;

pub fn chars_for_tokens(tokens: usize) -> usize {
    (tokens as f64 * iq_llm::CHARS_PER_TOKEN) as usize
}

pub fn max_background_chars(cfg: &iq_llm::Config) -> usize {
    background_share(cfg.prompt_char_budget())
}

pub fn background_share(prompt_chars: usize) -> usize {
    prompt_chars * 45 / 100
}

fn heading_of(game: &str) -> String {
    format!(
        "BACKGROUND FROM {} BOOKS (general knowledge, not facts about this game: use it to explain WHY things happened; \
never take moves, cards or numbers of this game from it)",
        game.to_uppercase()
    )
}

pub const STRATEGY: &str = "Always encourage strategic play: tie each comment to the strategic idea behind the decision, not only to its tactical detail, and end with one strategic habit for the player to practise next time.";

fn assemble(game: &str, framework: &str, refs: &[&reference::Section], rules: &str, entries: &[&culture::Entry]) -> String {
    let mut s = heading_of(game);
    s.push_str("\n\n=== FRAMEWORK ===\n");
    s.push_str(framework.trim());
    s.push_str("\n\n");
    s.push_str(STRATEGY);
    if !refs.is_empty() {
        s.push_str("\n\n=== REFERENCE (the sections that fit this game) ===\n");
        let texts: Vec<&str> = refs.iter().map(|r| r.text.trim()).collect();
        s.push_str(&texts.join("\n\n"));
    }
    if !entries.is_empty() {
        s.push_str("\n\n=== CULTURE ===\n");
        if !rules.trim().is_empty() {
            s.push_str("Rules of use (follow them whenever you use an entry):\n");
            s.push_str(rules.trim());
            s.push('\n');
        }
        s.push_str("Entries that fit this game's facts. Use at most two references, only where one truly fits the facts; otherwise make no cultural reference. Names may appear only in a sentence that uses an entry.\n");
        for e in entries {
            s.push_str(&format!("- {}\n", e.text));
        }
    }
    s.trim_end().to_string()
}

fn cut_framework(fw: &str) -> Option<String> {
    let mut parts: Vec<&str> = fw.split("\n## ").collect();
    if parts.len() <= 2 {
        return None;
    }
    parts.pop();
    Some(parts.join("\n## ") + "\n[later framework sections omitted: short form]")
}

pub fn compose(game: &str, book: &Book, sit: &Situation, recent: &[String], reference_chars: usize, max_chars: usize) -> Background {
    let sections = reference::parse(&book.reference);
    let mut refs = reference::pick(&sections, &sit.reference, reference_chars);
    let entries = culture::parse(&book.culture);
    let (mut chosen, tags_matched) = culture::select(&entries, &sit.tags, recent, CULTURE_MAX);
    let rules = culture::rules_of_use(&book.culture);
    let mut fw = book.framework.clone();
    let mut cut: Vec<String> = vec![];
    let note = |c: &mut Vec<String>, what: &str| {
        if !c.iter().any(|x| x == what) {
            c.push(what.to_string());
        }
    };
    loop {
        let doc_order = reference::in_document_order(&refs);
        let text = assemble(game, &fw, &doc_order, &rules, &chosen);
        if text.len() <= max_chars {
            return Background {
                text,
                sections: doc_order.iter().map(|r| r.heading.clone()).collect(),
                culture_used: chosen.iter().map(|e| e.name.clone()).collect(),
                tags_matched: if chosen.is_empty() { vec![] } else { tags_matched },
                cut,
            };
        }
        if !refs.is_empty() {
            refs.pop();
            note(&mut cut, "reference sections");
        } else if !chosen.is_empty() {
            chosen.pop();
            note(&mut cut, "culture");
        } else if let Some(c) = cut_framework(&fw) {
            fw = c;
            note(&mut cut, "framework sections");
        } else {
            return Background { text, sections: vec![], culture_used: vec![], tags_matched: vec![], cut };
        }
    }
}

pub fn attach(
    req: &mut iq_llm::AnalysisRequest,
    game: &str,
    book: Option<&Book>,
    sit: &Situation,
    recent: &[String],
    reference_chars: usize,
    max_chars: usize,
) -> Option<Background> {
    let b = compose(game, book?, sit, recent, reference_chars, max_chars);
    req.background = b.text.clone();
    Some(b)
}
