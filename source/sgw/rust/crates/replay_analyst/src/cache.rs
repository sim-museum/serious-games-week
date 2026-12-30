// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use serde_json::Value;
use sha2::{Digest, Sha256};
use std::ffi::OsString;
use std::path::{Path, PathBuf};

pub fn key(facts: &Value, framework: &str, culture: &str, prompt_version: &str, model_id: &str) -> String {
    key_with_reference(facts, framework, "", culture, prompt_version, model_id)
}

pub fn key_with_reference(facts: &Value, framework: &str, reference: &str, culture: &str, prompt_version: &str, model_id: &str) -> String {
    let mut h = Sha256::new();
    let facts = facts.to_string();
    let mut parts = vec![facts.as_str(), framework];
    if !reference.is_empty() {
        parts.push(reference);
    }
    parts.extend([culture, prompt_version, model_id]);
    for part in parts {
        h.update((part.len() as u64).to_le_bytes());
        h.update(part.as_bytes());
    }
    h.finalize().iter().take(8).map(|b| format!("{b:02x}")).collect()
}

pub fn path(base: &Path, key: &str) -> PathBuf {
    let mut s: OsString = base.as_os_str().to_owned();
    s.push(format!(".analysis.{key}.json"));
    PathBuf::from(s)
}

pub fn base_for_facts(facts_file: &Path) -> PathBuf {
    let name = facts_file.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
    let stem = name.strip_suffix(".facts.json").or_else(|| name.strip_suffix(".json")).unwrap_or(&name).to_string();
    facts_file.with_file_name(stem)
}

pub fn load(p: &Path) -> Option<Value> {
    let v: Value = serde_json::from_str(&std::fs::read_to_string(p).ok()?).ok()?;
    v.get("analysis")?;
    Some(v)
}

pub fn store(p: &Path, doc: &Value) -> std::io::Result<()> {
    let tmp = p.with_extension("json.tmp");
    std::fs::write(&tmp, serde_json::to_string_pretty(doc).unwrap_or_default())?;
    std::fs::rename(&tmp, p)
}
