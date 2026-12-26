# SPDX-License-Identifier: MPL-2.0
# This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
# distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
import glob

import json
import os
import sys

KATRAIN = "/home/user/sgw/THU/katrain-fork"
sys.path.insert(0, KATRAIN)
os.environ.setdefault("SGW_OFF", "1")

from katrain.core.base_katrain import KaTrainBase
from katrain.core.game import BaseGame, IllegalMoveException, KaTrainSGF, Move
from katrain.core.game_node import GameNode

HERE = os.path.dirname(os.path.abspath(__file__))
GOLDEN = os.path.join(HERE, "golden")
CORPUS = os.path.join(HERE, "corpus")


class MockKaTrain(KaTrainBase):
    pass


_KT = None


def katrain():
    global _KT
    if _KT is None:
        _KT = MockKaTrain(force_package_config=True, debug_level=0)
    return _KT


def corpus_files():
    out = []
    for sub in ("repo", "edge", "synth"):
        out += sorted(glob.glob(os.path.join(CORPUS, sub, "*.sgf")))
    return out


def corpus_name(path):
    return os.path.relpath(path, CORPUS)


def load(path):
    return KaTrainSGF.parse_file(path)


def canon_state(game):
    sx, sy = game.board_size
    rows = []
    for y in range(sy):
        row = ""
        for x in range(sx):
            c = game.board[y][x]
            row += "-" if c < 0 else game.chains[c][0].player
        rows.append(row)
    chains = []
    for ch in game.chains:
        if ch:
            stones = sorted(m.coords for m in ch)
            chains.append(ch[0].player + ":" + ";".join(f"{x},{y}" for x, y in stones))
    chains.sort()
    pr = sorted(f"{m.player}:{m.coords[0]},{m.coords[1]}" for m in game.prisoners)
    lc = sorted(f"{m.player}:{m.coords[0]},{m.coords[1]}" for m in game.last_capture)
    return "\n".join(rows) + "\n#" + "|".join(chains) + "\n#" + "|".join(pr) + "\n#" + "|".join(lc)


def fnv1a(text):
    h = 0xCBF29CE484222325
    for b in text.encode():
        h = ((h ^ b) * 0x100000001B3) & 0xFFFFFFFFFFFFFFFF
    return format(h, "016x")


def state_hash(game):
    return fnv1a(canon_state(game))


def write_jsonl(name, rows):
    with open(os.path.join(GOLDEN, name), "w", encoding="utf-8") as f:
        for r in rows:
            f.write(json.dumps(r, ensure_ascii=False) + "\n")
    print(name, len(rows), "rows")


def new_base_game(root):
    return BaseGame(katrain(), move_tree=root)
