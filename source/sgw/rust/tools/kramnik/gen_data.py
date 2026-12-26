#!/usr/bin/env python3
# SPDX-License-Identifier: MPL-2.0
# This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
# distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
import json
import shutil

from dumplib import *
from kramnikchess.lessons import LESSONS

OUT = os.path.join(HERE, "..", "..", "crates", "games", "kramnik", "data")
rows = [dict(key=l.key, title=l.title, level=l.level, text=l.text, opponent=l.opponent,
             exercises=[dict(fen=e.fen, prompt=e.prompt, solutions=list(e.solutions), explain=e.explain,
                             source=e.source, quiz=e.quiz) for e in l.exercises]) for l in LESSONS]
with open(os.path.join(OUT, "lessons.json"), "w") as f:
    json.dump(rows, f, ensure_ascii=False, indent=1)
shutil.copyfile(os.path.join(PKG, "kramnikchess", "puzzles.json"), os.path.join(OUT, "puzzles.json"))
print(len(rows), "lessons", sum(len(r["exercises"]) for r in rows), "exercises")
