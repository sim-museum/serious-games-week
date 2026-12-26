// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
pub const SECTIONS: [(&str, &str); 9] = [
    ("rules", "Rules"),
    ("howto", "How to play"),
    ("screens", "Screens"),
    ("commands", "Commands"),
    ("settings", "Settings"),
    ("aids", "Aids"),
    ("multiplayer", "Multiplayer: Host and Join"),
    ("reports", "Reports and PDF"),
    ("troubleshooting", "Troubleshooting"),
];

#[derive(Clone, Debug, PartialEq)]
pub struct Topic {
    pub id: String,
    pub title: String,
    pub body: String,
    pub parent: Option<usize>,
    pub children: Vec<usize>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Context {
    pub id: String,
    pub title: String,
    pub topic: String,
    pub text: String,
}

#[derive(Clone, Debug, Default)]
pub struct Book {
    pub title: String,
    pub topics: Vec<Topic>,
    pub roots: Vec<usize>,
    pub contexts: Vec<Context>,
}

fn tidy_body(lines: &[String]) -> String {
    let mut out: Vec<String> = Vec::new();
    for l in lines {
        let t = l.trim_end();
        if let Some(b) = t.trim_start().strip_prefix("- ") {
            out.push(format!("\u{2022} {}", b.trim()));
        } else {
            out.push(t.trim_start().to_string());
        }
    }
    while out.first().is_some_and(|l| l.is_empty()) {
        out.remove(0);
    }
    while out.last().is_some_and(|l| l.is_empty()) {
        out.pop();
    }
    let mut joined: Vec<String> = Vec::new();
    for l in out {
        let cont = !l.is_empty() && !l.starts_with('\u{2022}') && joined.last().is_some_and(|p| !p.is_empty() && !p.ends_with(':'));
        let prev_bullet = joined.last().is_some_and(|p| p.starts_with('\u{2022}'));
        if cont && !prev_bullet {
            let p = joined.last_mut().unwrap();
            p.push(' ');
            p.push_str(&l);
        } else if cont && prev_bullet && l.starts_with("  ") {
            let p = joined.last_mut().unwrap();
            p.push(' ');
            p.push_str(l.trim());
        } else {
            joined.push(l);
        }
    }
    joined.join("\n")
}

impl Book {
    pub fn parse(text: &str) -> Result<Book, String> {
        let mut b = Book::default();
        enum Cur {
            None,
            Topic(usize),
            Context(usize),
        }
        let mut cur = Cur::None;
        let mut lines: Vec<String> = Vec::new();
        let mut stack: Vec<(usize, usize)> = Vec::new();
        let flush = |b: &mut Book, cur: &Cur, lines: &mut Vec<String>| {
            let body = tidy_body(lines);
            match *cur {
                Cur::Topic(t) => b.topics[t].body = body,
                Cur::Context(c) => b.contexts[c].text = body,
                Cur::None => {}
            }
            lines.clear();
        };
        for (n, raw) in text.lines().enumerate() {
            let line = raw.trim_end();
            if let Some(t) = line.strip_prefix("% ") {
                b.title = t.trim().into();
                continue;
            }
            if line.starts_with('#') {
                flush(&mut b, &cur, &mut lines);
                let level = line.chars().take_while(|c| *c == '#').count();
                let rest = line[level..].trim();
                let (id, title) = rest.split_once('|').ok_or_else(|| format!("line {}: a topic needs \"id | title\": {line}", n + 1))?;
                let (id, title) = (id.trim().to_string(), title.trim().to_string());
                if b.find(&id).is_some() {
                    return Err(format!("line {}: topic id {id} twice", n + 1));
                }
                while stack.last().is_some_and(|(l, _)| *l >= level) {
                    stack.pop();
                }
                if level > 1 && stack.last().is_none_or(|(l, _)| *l != level - 1) {
                    return Err(format!("line {}: {id} has no parent one level up", n + 1));
                }
                let parent = stack.last().map(|(_, t)| *t);
                let k = b.push(parent, id, title, String::new());
                stack.push((level, k));
                cur = Cur::Topic(k);
                continue;
            }
            if let Some(rest) = line.strip_prefix("@context ") {
                flush(&mut b, &cur, &mut lines);
                let (head, topic) = rest.split_once("->").ok_or_else(|| format!("line {}: a context needs \"-> topic\": {line}", n + 1))?;
                let (id, title) = head.split_once('|').ok_or_else(|| format!("line {}: a context needs \"id | title\": {line}", n + 1))?;
                if b.context(id.trim()).is_some() {
                    return Err(format!("line {}: context {} twice", n + 1, id.trim()));
                }
                b.contexts.push(Context { id: id.trim().into(), title: title.trim().into(), topic: topic.trim().into(), text: String::new() });
                cur = Cur::Context(b.contexts.len() - 1);
                continue;
            }
            lines.push(line.to_string());
        }
        flush(&mut b, &cur, &mut lines);
        Ok(b)
    }

    fn push(&mut self, parent: Option<usize>, id: String, title: String, body: String) -> usize {
        let k = self.topics.len();
        self.topics.push(Topic { id, title, body, parent, children: Vec::new() });
        match parent {
            Some(p) => self.topics[p].children.push(k),
            None => self.roots.push(k),
        }
        k
    }

    pub fn add(&mut self, parent: Option<&str>, id: &str, title: &str, body: &str) -> usize {
        if let Some(k) = self.find(id) {
            self.topics[k].title = title.into();
            self.topics[k].body = body.into();
            return k;
        }
        let p = parent.and_then(|p| self.find(p));
        self.push(p, id.into(), title.into(), body.into())
    }

    pub fn add_context(&mut self, id: &str, title: &str, topic: &str, text: &str) {
        self.contexts.retain(|c| c.id != id);
        self.contexts.push(Context { id: id.into(), title: title.into(), topic: topic.into(), text: text.into() });
    }

    pub fn find(&self, id: &str) -> Option<usize> {
        self.topics.iter().position(|t| t.id == id)
    }

    pub fn context(&self, id: &str) -> Option<&Context> {
        self.contexts.iter().find(|c| c.id == id)
    }

    pub fn path(&self, k: usize) -> String {
        let mut v = vec![self.topics[k].title.as_str()];
        let mut p = self.topics[k].parent;
        while let Some(q) = p {
            v.push(self.topics[q].title.as_str());
            p = self.topics[q].parent;
        }
        v.reverse();
        v.join(" > ")
    }

    pub fn search(&self, q: &str) -> Vec<usize> {
        let words: Vec<String> = q.split_whitespace().map(|w| w.to_lowercase()).collect();
        if words.is_empty() {
            return Vec::new();
        }
        let mut title_hits = Vec::new();
        let mut body_hits = Vec::new();
        for (k, t) in self.topics.iter().enumerate() {
            let (tt, tb) = (t.title.to_lowercase(), t.body.to_lowercase());
            if words.iter().all(|w| tt.contains(w)) {
                title_hits.push(k);
            } else if words.iter().all(|w| tt.contains(w) || tb.contains(w)) {
                body_hits.push(k);
            }
        }
        title_hits.extend(body_hits);
        title_hits
    }

    pub fn walk(&self) -> Vec<usize> {
        fn go(b: &Book, k: usize, out: &mut Vec<usize>) {
            out.push(k);
            for &c in &b.topics[k].children {
                go(b, c, out);
            }
        }
        let mut out = Vec::new();
        for &r in &self.roots {
            go(self, r, &mut out);
        }
        out
    }

    pub fn problems(&self, context_ids: &[&str]) -> Vec<String> {
        let mut out = Vec::new();
        for (id, title) in SECTIONS {
            match self.find(id) {
                Some(k) if self.topics[k].parent.is_none() => {}
                Some(_) => out.push(format!("section {id} ({title}) is not at the top")),
                None => out.push(format!("section {id} ({title}) is missing")),
            }
        }
        for c in &self.contexts {
            if self.find(&c.topic).is_none() {
                out.push(format!("context {} points at a missing topic {}", c.id, c.topic));
            }
            if c.text.trim().is_empty() {
                out.push(format!("context {} has no description", c.id));
            }
        }
        for id in context_ids {
            if self.context(id).is_none() {
                out.push(format!("the game's context {id} is not in the book"));
            }
        }
        for t in &self.topics {
            if t.body.trim().is_empty() && t.children.is_empty() {
                out.push(format!("topic {} is empty", t.id));
            }
        }
        if self.walk().len() != self.topics.len() {
            out.push("some topics are not in the tree".into());
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_book_parses_into_a_tree() {
        let b = Book::parse(
            "% Test\n# rules | Rules\nPlay well.\n\n- one\n- two\n## rules.a | Part A\nA text\nthat wraps.\n# howto | How to play\nGo.\n@context x | X -> rules.a\nOn X.\n",
        )
        .unwrap();
        assert_eq!(b.title, "Test");
        assert_eq!(b.roots.len(), 2);
        assert_eq!(b.topics[0].body, "Play well.\n\n\u{2022} one\n\u{2022} two");
        assert_eq!(b.topics[1].body, "A text that wraps.");
        assert_eq!(b.path(1), "Rules > Part A");
        assert_eq!(b.context("x").unwrap().text, "On X.");
        assert_eq!(b.search("wraps"), vec![1]);
        assert!(Book::parse("## a | orphan\n").is_err());
        let p = b.problems(&["x", "y"]);
        assert!(p.iter().any(|l| l.contains("section screens")) && p.iter().any(|l| l.contains("context y")), "{p:?}");
    }
}
