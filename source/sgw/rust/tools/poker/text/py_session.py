#!/usr/bin/env python3
# SPDX-License-Identifier: MPL-2.0
# This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
# distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
import datetime as _dt
import os
import random
import sys

os.environ.setdefault("SGW_OFF", "1")
os.environ.setdefault("QT_QPA_PLATFORM", "offscreen")
REPO = "/home/user/sgw/MON/pokerIQ"
sys.path.insert(0, REPO)


def main():
    import pokerIQ as pk

    seed = int(sys.argv[1])
    flags = sys.argv[2] if len(sys.argv) > 2 else "-"

    class FakeDT(_dt.datetime):
        @classmethod
        def now(cls, tz=None):
            return cls(2026, 1, 2, 3, 4, 5)

    pk.datetime = FakeDT
    pk.clear_screen = lambda: None
    random.seed(seed)
    game = pk.TextModeGame(god_mode="g" in flags, show_tells="t" in flags, theory_of_mind="m" in flags)
    game.run()


if __name__ == "__main__":
    main()
