// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use indexmap::IndexMap;
use serde_json::Value;
use std::sync::OnceLock;

struct Data {
    concepts: IndexMap<String, [String; 3]>,
    pages: IndexMap<String, String>,
}

fn data() -> &'static Data {
    static D: OnceLock<Data> = OnceLock::new();
    D.get_or_init(|| {
        let v: Value = serde_json::from_str(include_str!("../data/go_concepts.json")).unwrap();
        let concepts = v["CONCEPTS"]
            .as_object()
            .unwrap()
            .iter()
            .map(|(k, t)| (k.clone(), [t[0].as_str().unwrap().to_string(), t[1].as_str().unwrap().to_string(), t[2].as_str().unwrap().to_string()]))
            .collect();
        let pages = v["PAGE_CONCEPTS"].as_object().unwrap().iter().map(|(k, s)| (k.clone(), s.as_str().unwrap().to_string())).collect();
        Data { concepts, pages }
    })
}

pub fn concepts() -> &'static IndexMap<String, [String; 3]> {
    &data().concepts
}

pub fn has(key: &str) -> bool {
    data().concepts.contains_key(key)
}

pub fn concept(key: &str) -> Option<&'static [String; 3]> {
    data().concepts.get(key)
}

pub fn page_concepts() -> &'static IndexMap<String, String> {
    &data().pages
}

pub fn is_shape_key(key: &str) -> bool {
    has(key) && key.chars().next().is_some_and(|c| c.is_uppercase())
}
