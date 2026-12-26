// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use biq_core::play::{decl_infer, disc_read, learned_infer};
use std::path::PathBuf;

#[test]
fn the_three_models_load_from_the_learned_folder() {
    let src = std::env::var_os("BIQ_LEARNED_SRC")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from(std::env::var_os("HOME").unwrap_or_default()).join("sgw/FRI/bridge_data/learned_infer"));
    let scratch = std::env::temp_dir().join(format!("biq_learned_{}", std::process::id()));
    let home = scratch.join("home");
    std::fs::create_dir_all(&home).unwrap();
    unsafe {
        std::env::set_var("HOME", &home);
        std::env::set_var("BIQ_LEARNED_INFER_DIR", &src);
        for v in ["BIQ_DECL_INFER_FILE", "BIQ_DISC_MODEL_FILE", "BIQ_PLAY_INFER_DIR"] {
            std::env::remove_var(v);
        }
    }
    assert_eq!(decl_infer::model_file(), src.join("s15/decl_infer.npz"));
    if !src.join("model.npz").is_file() {
        eprintln!("no learned models at {} (paths checked only)", src.display());
        let _ = std::fs::remove_dir_all(&scratch);
        return;
    }
    assert!(learned_infer::available(), "model.npz from {}", src.display());
    assert!(decl_infer::available(), "s15/decl_infer.npz from {}", src.display());
    assert!(disc_read::model().is_some(), "s25/disc_model.npz from {}", src.display());
    let _ = std::fs::remove_dir_all(&scratch);
}
