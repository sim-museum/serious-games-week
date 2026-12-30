// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use serde_json::Value;
use std::sync::OnceLock;

#[derive(Clone, Debug, PartialEq)]
pub struct Exercise {
    pub fen: String,
    pub prompt: String,
    pub solutions: Vec<String>,
    pub explain: String,
    pub source: String,
    pub quiz: bool,
}

impl Exercise {
    pub fn new(fen: &str, prompt: &str, solutions: Vec<String>, explain: &str) -> Exercise {
        Exercise { fen: fen.into(), prompt: prompt.into(), solutions, explain: explain.into(), source: String::new(), quiz: true }
    }

    pub fn to_json(&self) -> Value {
        serde_json::json!({"fen": self.fen, "prompt": self.prompt, "solutions": self.solutions, "explain": self.explain, "source": self.source, "quiz": self.quiz})
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Lesson {
    pub key: String,
    pub title: String,
    pub level: String,
    pub text: String,
    pub exercises: Vec<Exercise>,
    pub opponent: String,
}

impl Lesson {
    pub fn to_json(&self) -> Value {
        serde_json::json!({"key": self.key, "title": self.title, "level": self.level, "text": self.text, "opponent": self.opponent,
            "exercises": self.exercises.iter().map(Exercise::to_json).collect::<Vec<_>>()})
    }
}

fn s(v: &Value) -> String {
    v.as_str().unwrap_or_default().to_string()
}

fn parse() -> Vec<Lesson> {
    let rows: Vec<Value> = serde_json::from_str(include_str!("../data/lessons.json")).expect("lessons.json");
    rows.iter()
        .map(|l| Lesson {
            key: s(&l["key"]),
            title: s(&l["title"]),
            level: s(&l["level"]),
            text: s(&l["text"]),
            opponent: s(&l["opponent"]),
            exercises: l["exercises"]
                .as_array()
                .unwrap()
                .iter()
                .map(|e| Exercise {
                    fen: s(&e["fen"]),
                    prompt: s(&e["prompt"]),
                    solutions: e["solutions"].as_array().unwrap().iter().map(s).collect(),
                    explain: s(&e["explain"]),
                    source: s(&e["source"]),
                    quiz: e["quiz"].as_bool().unwrap_or(true),
                })
                .collect(),
        })
        .collect()
}

pub const DROPPED_LESSON: &str = "files";

pub fn lessons() -> &'static [Lesson] {
    static ALL: OnceLock<Vec<Lesson>> = OnceLock::new();
    static TAUGHT: OnceLock<Vec<Lesson>> = OnceLock::new();
    if crate::fixes::on(crate::fixes::Fix::NoDuplicateLesson) {
        TAUGHT.get_or_init(|| parse().into_iter().filter(|l| l.key != DROPPED_LESSON).collect())
    } else {
        ALL.get_or_init(parse)
    }
}

pub fn by_key(key: &str) -> Option<&'static Lesson> {
    lessons().iter().find(|l| l.key == key)
}
