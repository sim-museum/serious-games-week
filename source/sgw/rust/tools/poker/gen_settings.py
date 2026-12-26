#!/usr/bin/env python3
# SPDX-License-Identifier: MPL-2.0
# This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
# distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
import json
import os
import shutil
import sys
import tempfile
from types import SimpleNamespace

HERE = os.path.dirname(os.path.abspath(__file__))
OUT = os.path.join(HERE, "settings_fixture")
sys.path.insert(0, "/home/user/sgw/MON/pokerIQ")
os.environ.setdefault("SGW_OFF", "1")
os.environ.setdefault("QT_QPA_PLATFORM", "offscreen")


def main():
    from PyQt6.QtCore import QSettings
    import pokerIQ as pk
    expected = {}
    cases = {
        "v4": dict(main={"use_visible_cards_only": False, "legacy_colors": True, "randomize_bots_enabled": False,
                         "beat_defaults_unlocked": True, "bot_preference/schema_version": 4,
                         "bot_preference/seat_1": "tom", "bot_preference/seat_2": "my bot, 1", "bot_preference/seat_5": "default", "bot_preference/seat_3": "Ünï € x"},
                   learn={"hands": 17, "profit": -200.5, "sumsq": 40000.0,
                          "opponent_stats": json.dumps({"Tight Tim": {"hands": 3, "vpip": 1}, "Ünï €": {"a": "q\"\\x"}}),
                          "bankroll": 3500},
                   life={"bankroll": 777}),
        "v2": dict(main={"legacy_colors": False, "bot_preference/schema_version": 2, "bot_preference/seat_1": "shark"},
                   learn={"hands": 1, "profit": -200.0, "sumsq": 40000.0, "opponent_stats": ""},
                   life={}),
        "empty": dict(main={}, learn={}, life={}),
    }
    shutil.rmtree(OUT, ignore_errors=True)
    for name, c in cases.items():
        home = tempfile.mkdtemp(prefix="piq_set_")
        cfg = os.path.join(home, ".config")
        os.environ["HOME"] = home
        os.environ["XDG_CONFIG_HOME"] = cfg
        QSettings.setPath(QSettings.Format.NativeFormat, QSettings.Scope.UserScope, cfg)
        for (org, app), vals in ((("PokerIQ", "PokerIQ"), c["main"]), (("PokerIQ", "PokerIQ-Learning"), c["learn"]),
                                 (("sgl", "pokerIQ_lifetime"), c["life"])):
            s = QSettings(org, app)
            for k, v in vals.items():
                s.setValue(k, v)
            s.sync()
            del s
        for sub in ("PokerIQ", "sgl"):
            d = os.path.join(cfg, sub)
            if os.path.isdir(d):
                shutil.copytree(d, os.path.join(OUT, name, sub))
        m = QSettings("PokerIQ", "PokerIQ")
        lrn = QSettings("PokerIQ", "PokerIQ-Learning")
        life = QSettings("sgl", "pokerIQ_lifetime")
        stub = SimpleNamespace(settings=m, players=[None] * 6, bot_preferences={})
        e = {
            "use_visible_cards_only": m.value("use_visible_cards_only", True, type=bool),
            "legacy_colors": m.value("legacy_colors", False, type=bool),
            "randomize_bots_enabled": m.value("randomize_bots_enabled", True, type=bool),
            "beat_defaults_unlocked": m.value("beat_defaults_unlocked", False, type=bool),
            "schema_version": int(m.value("bot_preference/schema_version", 0) or 0),
            "hands": int(lrn.value("hands", 0, type=int)),
            "profit": float(lrn.value("profit", 0.0, type=float)),
            "sumsq": float(lrn.value("sumsq", 0.0, type=float)),
            "opponent_stats": lrn.value("opponent_stats", ""),
            "bankroll": int(lrn.value("bankroll", 2000, type=int)),
            "lifetime_bankroll": int(life.value("bankroll", 2000, type=int)),
        }
        pk.PokerWindow._load_bot_preferences(SimpleNamespace(
            settings=m, players=[None] * 6, bot_preferences=stub.bot_preferences,
            BOT_PREFS_SCHEMA_VERSION=pk.PokerWindow.BOT_PREFS_SCHEMA_VERSION))
        e["bot_preferences_after_load"] = [stub.bot_preferences.get(i) for i in range(6)]
        e["schema_after_load"] = int(m.value("bot_preference/schema_version", 0) or 0)
        expected[name] = e
        del m, lrn, life
    json.dump(expected, open(os.path.join(OUT, "expected.json"), "w"), indent=1, ensure_ascii=True)
    print(json.dumps(expected, indent=1)[:1500])


if __name__ == "__main__":
    main()
