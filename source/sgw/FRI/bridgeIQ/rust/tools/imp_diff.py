#!/usr/bin/env python3
# SPDX-License-Identifier: MPL-2.0
# This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
# distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
import importlib.util
import json
import os
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
MODELS = os.path.normpath(os.path.join(HERE, "..", "..", "bridgeIQ", "backend", "models.py"))


def load_models():
    spec = importlib.util.spec_from_file_location("bq_models_u7a", MODELS)
    mod = importlib.util.module_from_spec(spec)
    sys.modules["bq_models_u7a"] = mod
    spec.loader.exec_module(mod)
    return mod


def run(m, table, board, ns):
    return m.BenBoardRun(table=table, board_number=board, pavlicek_id="", original_hands={}, ns_score=ns, ew_score=-ns, played=True)


def match_of(m, pairs, first=1):
    t = m.BenTeamsMatch(match_id="u7a")
    for i, (o, c) in enumerate(pairs):
        b = first + i
        t.board_runs[b] = {m.BenTable.OPEN: run(m, m.BenTable.OPEN, b, o), m.BenTable.CLOSED: run(m, m.BenTable.CLOSED, b, c)}
    return t


def main():
    src, dst = sys.argv[1], sys.argv[2]
    data = json.load(open(src))
    m = load_models()
    pairs = data["pairs"]
    size = int(data.get("match_size", 5))
    swings = [match_of(m, [p]).get_imp_swing(1) for p in pairs]
    totals = []
    for i in range(0, len(pairs), size):
        ns, ew = match_of(m, pairs[i:i + size]).get_total_imps()
        totals.append(ns - ew)
    json.dump({"swings": swings, "totals": totals}, open(dst, "w"))


if __name__ == "__main__":
    main()
