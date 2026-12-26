#!/usr/bin/env python3
# SPDX-License-Identifier: MPL-2.0
# This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
# distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
"""Differential checks of the Rust U14b features against the PyQt code, no window shown (example `u14_dump`, built already).

  venv/bin/python rust/tools/diff_u14.py deps N SEED WORKDIR        backend/bid_dependency.parse_dependencies (accepted or refused, the error text,
                                                                    the canonical text of every line) v Rust bid_dependency on every line of the
                                                                    shipped BIDRULE catalogues and N random texts (good, near-miss and junk)
  venv/bin/python rust/tools/diff_u14.py catalogue WORKDIR          the five shipped CONFIG/BIDRULE/*.json through the Rust editor's reader and writer:
                                                                    every entry must come back as the Python file has it; and the dialog's own Load
                                                                    (BidMeaningForm) must read what Rust wrote
  venv/bin/python rust/tools/diff_u14.py lead N SEED WORKDIR        the default lead conventions' card v native_lead._pick_card_from_suit on N random holdings
Exit 0 only when nothing differs (PyQt bugs the checks find are printed as "PyQt bug" and are not differences).
"""
import glob
import json
import os
import random
import subprocess
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.dirname(os.path.dirname(HERE))
sys.path.insert(0, os.path.join(ROOT, "bridgeIQ"))
os.environ.setdefault("QT_QPA_PLATFORM", "offscreen")
EX = os.path.join(ROOT, "rust", "target", "release", "examples", "u14_dump")
ENV = dict(os.environ, IQ_LLM_BASE_URL="http://127.0.0.1:9/v1", IQ_LLM_KEEP_WARM="0")
DIFFS = []
COUNTS = {}
VARS = ['mS1', 'mS2', 'mS3', 'mS4', 'S1', 'S2', 'S3', 'S4', 'TP(S1)', 'TP(C)', 'TP(D)', 'TP(H)', 'TP(S)', 'HP~C', 'HP~D', 'HP~H', 'HP~S',
        '(>SH)', '(<SH)', '(>DC)', '(<DC)', 'mC', 'mD', 'mH', 'mS', 'sC', 'sD', 'sH', 'sS', 'HP', 'LP', 'TP', 'C', 'D', 'H', 'S']
CMPS = ['>=', '<=', '==', '!=', '=', '>', '<']
NUMS = ['0', '1', '2', '12', '40', '4.2', '0.5', '+3', '-2', '-0.5', '3.0', '1.23456789', '99999999999999999999', '007', '.5', '5.', '1e3', 'x', '', '-']


def run_rust(cmd, inp, work):
    os.makedirs(work, exist_ok=True)
    i, o = os.path.join(work, f"{cmd}_in.json"), os.path.join(work, f"{cmd}_rust.json")
    json.dump(inp, open(i, "w"))
    subprocess.check_call([EX, cmd, i, o], env=ENV)
    return json.load(open(o))


def note(kind, ok=True):
    COUNTS[kind] = COUNTS.get(kind, 0) + 1
    if not ok:
        DIFFS.append(kind)


def atom(rnd):
    r = rnd.random()
    var = rnd.choice(VARS) if r > 0.08 else rnd.choice(['Q', 'hp', 'HP~', 'T', 'S10', ''])
    sep = rnd.choice([' ', '', '  ', '\t'])
    cmp = rnd.choice(CMPS) if rnd.random() > 0.05 else rnd.choice(['', '=>', '~', '=<'])
    return f"{var}{sep}{cmp}{sep}{rnd.choice(NUMS)}{rnd.choice(['', '', '', ' x', ' 3'])}"


def clause(rnd):
    return rnd.choice([' & ', '&', ' &  ']).join(atom(rnd) for _ in range(rnd.randint(1, 3)))


def line(rnd):
    r = rnd.random()
    if r < 0.15:
        return rnd.choice(['', '   ', '# a comment', '#HP >= 3'])
    if r < 0.55:
        return clause(rnd)
    if r < 0.9:
        return clause(rnd) + rnd.choice([' -> ', '->', ' ->  ']) + clause(rnd)
    return rnd.choice(['->', 'HP >= 12 -> ', ' -> HP >= 3', '& &', 'HP >= 12 &', 'HP >= 12 -> S >= 4 -> H >= 3'])


def diff_deps(n, seed, work):
    from backend.bid_dependency import parse_dependencies
    rnd = random.Random(seed)
    texts = []
    for f in sorted(glob.glob(os.path.join(ROOT, "bridgeIQ", "CONFIG", "BIDRULE", "*.json"))):
        for e in json.load(open(f)).values():
            d = e.get("dependencies", "")
            texts.append(d)
            texts.extend(d.split("\n"))
    shipped = len(texts)
    for _ in range(n):
        k = rnd.choice([1, 1, 2, 3, 4])
        texts.append(rnd.choice(['\n', '\r\n']).join(line(rnd) for _ in range(k)))
    py = []
    for t in texts:
        try:
            py.append({"ok": True, "err": "", "lines": [str(d) for d in parse_dependencies(t)]})
        except Exception as ex:
            py.append({"ok": False, "err": str(ex), "lines": []})
    rs = run_rust("deps", texts, work)
    for i, (a, b) in enumerate(zip(py, rs)):
        same = a == b
        note("deps", same)
        if not same:
            print("DIFF", repr(texts[i]), "\n  py", a, "\n  rs", b)
    note("deps_shipped_examined", True) if shipped else None
    COUNTS["deps_shipped_texts"] = shipped
    COUNTS["deps_accepted"] = sum(1 for a in py if a["ok"])
    COUNTS["deps_refused"] = sum(1 for a in py if not a["ok"])


def diff_catalogue(work):
    from ui.dialogs.bid_meaning_editor import BidMeaningForm
    from dataclasses import asdict
    files = sorted(glob.glob(os.path.join(ROOT, "bridgeIQ", "CONFIG", "BIDRULE", "*.json")))
    rs = run_rust("catalogue", files, work)
    for f, back in zip(files, rs):
        orig = json.load(open(f))
        same = orig == back
        note("catalogue_file", same)
        if not same:
            for k in sorted(set(orig) | set(back)):
                if orig.get(k) != back.get(k):
                    print("DIFF", os.path.basename(f), k, "\n  py ", orig.get(k), "\n  rs ", back.get(k))
                    break
        for k, data in back.items():
            form = BidMeaningForm()
            for kk, v in data.items():
                if hasattr(form, kk):
                    setattr(form, kk, v)
            ok = asdict(form) == orig.get(k)
            note("catalogue_entry_loads_in_pyqt", ok)
            if not ok:
                print("DIFF PyQt load of", k)
    odd = sum(1 for f in files for k, v in json.load(open(f)).items() if v.get("bid") != k)
    if odd:
        print(f"PyQt bug: {odd} shipped entries have a key different from their bid field (\"2C over 1NT\" v \"2C\"); PyQt's save keys by the bid field, so editing one would overwrite the plain call; Rust keys by the catalogue key")


def diff_lead(n, seed, work):
    from backend.native_lead import _pick_card_from_suit
    from backend.models import Card, Rank, Suit
    rnd = random.Random(seed)
    ranks = list(range(13))
    cases, py = [], []
    for _ in range(n):
        k = rnd.randint(1, 13) if rnd.random() < 0.3 else rnd.randint(2, 7)
        rs = sorted(rnd.sample(ranks, k))
        if rnd.random() < 0.3:
            rs = sorted(set(rs) | set(rnd.sample([0, 1, 2, 3, 4], rnd.randint(1, 3))))
        trump, partners = rnd.random() < 0.5, rnd.random() < 0.3
        cards = [f"S{'AKQJT98765432'[r]}" for r in rs]
        cases.append({"cards": cards, "trump": trump, "partners": partners})
        pc = [Card(Suit.SPADES, Rank(r + 1) if False else list(Rank)[r]) for r in rs]
        c = _pick_card_from_suit(pc, trump, partners, Suit.HEARTS if trump else None)
        py.append(f"S{c.rank.to_char() if hasattr(c.rank, 'to_char') else 'AKQJT98765432'[list(Rank).index(c.rank)]}")
    rs_out = run_rust("lead", cases, work)
    for c, a, b in zip(cases, py, rs_out):
        note("lead", a == b)
        if a != b:
            print("DIFF", c, "py", a, "rs", b)


def main():
    args = sys.argv[1:]
    cmd = args[0]
    if cmd == "deps":
        diff_deps(int(args[1]), int(args[2]), args[3])
    elif cmd == "catalogue":
        diff_catalogue(args[1])
    elif cmd == "lead":
        diff_lead(int(args[1]), int(args[2]), args[3])
    else:
        sys.exit(__doc__)
    print(cmd, "compared:", COUNTS)
    if DIFFS:
        print(f"{len(DIFFS)} DIFFERENCES")
        sys.exit(1)
    print("0 differences")


main()
