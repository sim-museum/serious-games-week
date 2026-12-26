// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use poker::settings::Settings;
use serde_json::Value;
use std::path::PathBuf;

fn tmp(name: &str) -> PathBuf {
    let d = std::env::temp_dir().join(format!("poker_settings_diff_{}_{}", std::process::id(), name));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).unwrap();
    d
}

#[test]
fn qsettings_import_matches_python() {
    let base = PathBuf::from(format!("{}/../../../tools/poker/settings_fixture", env!("CARGO_MANIFEST_DIR")));
    let expected: Value = serde_json::from_str(&std::fs::read_to_string(base.join("expected.json")).unwrap()).unwrap();
    for (case, e) in expected.as_object().unwrap() {
        let qt = base.join(case);
        let cfg = tmp(case);
        let mut s = Settings::open(&cfg, &qt).unwrap();
        assert!(s.imported, "{case}: first run imports");
        let d = s.data.clone();
        assert_eq!(d.use_visible_cards_only, e["use_visible_cards_only"].as_bool().unwrap(), "{case} use_visible_cards_only");
        assert_eq!(d.legacy_colors, e["legacy_colors"].as_bool().unwrap(), "{case} legacy_colors");
        assert_eq!(d.randomize_bots_enabled, e["randomize_bots_enabled"].as_bool().unwrap(), "{case} randomize_bots_enabled");
        assert_eq!(d.beat_defaults_unlocked, e["beat_defaults_unlocked"].as_bool().unwrap(), "{case} beat_defaults_unlocked");
        assert_eq!(d.bot_preference_schema_version, e["schema_version"].as_i64().unwrap(), "{case} schema_version");
        assert_eq!(d.hands, e["hands"].as_i64().unwrap(), "{case} hands");
        assert_eq!(d.profit.to_bits(), e["profit"].as_f64().unwrap().to_bits(), "{case} profit");
        assert_eq!(d.sumsq.to_bits(), e["sumsq"].as_f64().unwrap().to_bits(), "{case} sumsq");
        assert_eq!(d.opponent_stats, e["opponent_stats"].as_str().unwrap(), "{case} opponent_stats");
        assert_eq!(d.bankroll, e["bankroll"].as_i64().unwrap(), "{case} bankroll");
        assert_eq!(d.lifetime_bankroll, e["lifetime_bankroll"].as_i64().unwrap(), "{case} lifetime_bankroll");
        let prefs = s.data.load_bot_preferences(6);
        let want: Vec<String> = e["bot_preferences_after_load"].as_array().unwrap().iter().map(|x| x.as_str().unwrap().to_string()).collect();
        assert_eq!(prefs, want, "{case} bot preferences after load");
        assert_eq!(s.data.bot_preference_schema_version, e["schema_after_load"].as_i64().unwrap(), "{case} schema after load");
        s.save().unwrap();
        let again = Settings::open(&cfg, &qt).unwrap();
        assert!(!again.imported);
        assert_eq!(again.data, s.data, "{case}: TOML round trip");
        let _ = std::fs::remove_dir_all(&cfg);
    }
}
