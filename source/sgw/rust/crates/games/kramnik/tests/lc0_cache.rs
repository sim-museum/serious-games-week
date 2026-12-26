// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use iq_engine::lc0;
use serde_json::{Value, json};
use std::path::{Path, PathBuf};
use std::process::Command;

fn repo() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../..").canonicalize().unwrap()
}

#[test]
fn lc0_cache_semantics_identical() {
    kramnik::fixes::set_all(false);
    let fake = repo().join("tools/kramnik/fake_uci.py");
    let top = std::env::temp_dir().join(format!("kramnik_lc0_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&top);
    let mk = |name: &str| -> PathBuf {
        let root = top.join(name);
        let eng = root.join("engine");
        std::fs::create_dir_all(eng.join("nets")).unwrap();
        std::fs::write(eng.join("nets/kramnik-a.pb.gz"), b"0123456789").unwrap();
        std::fs::write(eng.join("nets/kramnik-b.pb.gz"), b"01234567890123456789").unwrap();
        std::os::unix::fs::symlink(&fake, eng.join("lc0-kramnik-opencl")).unwrap();
        std::os::unix::fs::symlink("/bin/false", eng.join("lc0-kramnik-gpu")).unwrap();
        root
    };
    let (root_py, root_rs) = (mk("py"), mk("rs"));
    let (cache_py, cache_rs) = (top.join("cache_py.json"), top.join("cache_rs.json"));
    let o = Command::new("python3")
        .arg(repo().join("tools/kramnik/lc0_cache_py.py"))
        .arg(&root_py)
        .arg(&cache_py)
        .env("PYTHONDONTWRITEBYTECODE", "1")
        .output()
        .unwrap();
    assert!(o.status.success(), "{}", String::from_utf8_lossy(&o.stderr));
    let py: Vec<Value> = serde_json::from_slice(&o.stdout).unwrap();
    let paths = lc0::Paths::new(&root_rs);
    let text = |p: &Path| std::fs::read_to_string(p).ok();
    let probe = |b: &Path, k: &str, n: &Path| lc0::search_once(b, k, n, 60);
    let w = |b: &Path, k: &str, fresh: bool| lc0::works_with(&paths, &cache_rs, b, k, fresh, &probe);
    let (ok, bad) = (paths.opencl.clone(), paths.cuda.clone());
    let mut rs: Vec<Value> = vec![];
    rs.push(json!(["works", w(&ok, "opencl", false), text(&cache_rs)]));
    rs.push(json!(["cached", w(&ok, "opencl", false), text(&cache_rs)]));
    rs.push(json!(["fresh", w(&ok, "opencl", true), text(&cache_rs)]));
    rs.push(json!(["bad", w(&bad, "cuda-fp16", false), text(&cache_rs)]));
    std::fs::write(&cache_rs, "garbage").unwrap();
    rs.push(json!(["corrupt", w(&ok, "opencl", false), text(&cache_rs)]));
    std::fs::rename(&paths.nets, root_rs.join("engine/nets_gone")).unwrap();
    rs.push(json!(["nonet", w(&ok, "opencl", false), text(&cache_rs)]));
    assert_eq!(py.len(), rs.len());
    for (a, b) in py.iter().zip(&rs) {
        assert_eq!(a, b);
    }
    assert_eq!(py[0][1], json!(true));
    assert_eq!(py[3][1], json!(false));
    println!("lc0 cache: {} steps identical", rs.len());
    let _ = std::fs::remove_dir_all(&top);
}
