// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
#![allow(dead_code)]
use serde_json::Value;
use std::path::PathBuf;

pub fn tools_dir() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../../tools/go")
}

pub fn golden(name: &str) -> Vec<Value> {
    let p = tools_dir().join("golden").join(name);
    let text = std::fs::read_to_string(&p).unwrap_or_else(|e| panic!("{}: {e}", p.display()));
    text.lines().map(|l| serde_json::from_str(l).unwrap()).collect()
}

pub fn corpus_bytes(f: &str) -> Vec<u8> {
    std::fs::read(tools_dir().join("corpus").join(f)).unwrap_or_else(|e| panic!("{f}: {e}"))
}
