// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use go_ui::engine;

#[test]
fn the_images_appdir_and_own_files_win() {
    let base = std::env::var_os("TEST_SCRATCH").map_or_else(|| std::path::PathBuf::from(env!("CARGO_TARGET_TMPDIR")), Into::into);
    let t = base.join(format!("go_engine_paths_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&t);
    let root = t.join("image");
    let kd = root.join("THU/katago");
    std::fs::create_dir_all(kd.join("katago.AppDir")).unwrap();
    for f in ["katago.AppDir/AppRun", "main_model.bin.gz", "analysis_example.cfg", "b18c384nbt-humanv0.bin.gz"] {
        std::fs::write(kd.join(f), b"x").unwrap();
    }
    let other = t.join("other");
    std::fs::create_dir_all(&other).unwrap();
    for f in ["katago", "main_model.bin.gz", "analysis_example.cfg"] {
        std::fs::write(other.join(f), b"x").unwrap();
    }
    let home = t.join("home");
    std::fs::create_dir_all(home.join(".katrain")).unwrap();
    let o = |f: &str| other.join(f).to_string_lossy().to_string();
    let cfg = serde_json::json!({"engine": {"katago": o("katago"), "model": o("main_model.bin.gz"), "config": o("analysis_example.cfg")}});
    std::fs::write(home.join(".katrain/config.json"), cfg.to_string()).unwrap();
    unsafe {
        std::env::set_var("SGW_ROOT", &root);
        iq_common::test_support::isolate_home(&home);
        std::env::set_var("GO_KATAGO_BUILD", "opencl");
        for k in ["GO_KATAGO_EXE", "GO_KATAGO_MODEL", "GO_KATAGO_CONFIG", "GO_KATAGO_HUMAN"] {
            std::env::remove_var(k);
        }
    }
    let p = engine::discover(true).unwrap();
    assert_eq!(p.exe, kd.join("katago.AppDir/AppRun").to_string_lossy(), "{p:?}");
    assert_eq!(p.model, kd.join("main_model.bin.gz").to_string_lossy(), "{p:?}");
    assert_eq!(p.config, kd.join("analysis_example.cfg").to_string_lossy(), "{p:?}");
    std::fs::remove_dir_all(&t).unwrap();
}
