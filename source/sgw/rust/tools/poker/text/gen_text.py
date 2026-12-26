#!/usr/bin/env python3
# SPDX-License-Identifier: MPL-2.0
# This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
# distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
import os
import random
import shutil
import subprocess
import sys
import tempfile

HERE = os.path.dirname(os.path.abspath(__file__))
PY = "/home/user/sgw/MON/pokerIQ/venv/bin/python"
LOGNAME = "poker_log_20260102_030405.txt"


def lines_for(i, rng):
    special = {
        0: "",
        1: "\n",
        2: "\nh\n\nq\n",
        3: "\nn\nq\n",
        4: "\nfoo\nHELP\n  N  \nexit\n",
        5: "\r\nn\r\nc\r\nc\r\nc\r\nq\r\n",
    }
    if i in special:
        return special[i]
    profile = ["mixed", "passive", "allin", "raiser", "junk", "mixed"][i % 6]
    weights = {
        "mixed": [("c", 30), ("f", 12), ("r 20", 6), ("r", 3), ("a", 3), ("", 6), ("n", 4), ("r 7", 3),
                  ("x", 2), ("r abc", 2), ("h", 1), ("$30", 1), ("r 1000", 2), ("r $40", 2), ("r 50", 4), ("y", 2)],
        "passive": [("c", 70), ("f", 10), ("", 12), ("n", 5), ("y", 1)],
        "allin": [("a", 40), ("c", 20), ("", 12), ("n", 5), ("y", 6), ("r 99999", 3), ("allin", 4), ("all-in", 2)],
        "raiser": [("r 30", 10), ("r 60", 8), ("r", 6), ("45", 6), ("c", 12), ("f", 4), ("", 8), ("n", 4),
                   ("r a", 2), ("r -5", 2), ("r +30", 2), ("r 1_0", 1), ("r 0", 2), ("a", 2), ("y", 2)],
        "junk": [("zzz", 8), ("raise", 6), ("fold", 3), ("check", 4), ("call", 4), ("k", 2), ("rr 40", 2),
                 ("r  25", 2), ("r\t35", 2), ("A", 3), ("C", 10), ("F", 3), ("", 8), ("n", 5), ("N", 2),
                 ("new", 3), ("help", 1), ("y", 2), ("No", 1)],
    }[profile]
    pool = [w for w, k in weights for _ in range(k)]
    n = rng.randint(60, 380)
    body = [rng.choice(pool) for _ in range(n)]
    tail = rng.choice([["q"], ["q"], ["quit"], []])
    text = "\n".join(["" ] + body + tail)
    if rng.random() < 0.3:
        text += "\n"
    return text


def main():
    corpus = os.path.join(HERE, "corpus")
    os.makedirs(corpus, exist_ok=True)
    flag_cycle = ["-", "g", "t", "m", "gt", "-", "t", "g"]
    count = int(sys.argv[1]) if len(sys.argv) > 1 else 40
    for i in range(count):
        rng = random.Random(7000 + i)
        base = os.path.join(corpus, f"{i:02d}")
        if os.path.exists(base + ".in"):
            continue
        seed = 100 + i * 7
        flags = flag_cycle[i % len(flag_cycle)]
        data = lines_for(i, rng)
        work = tempfile.mkdtemp(prefix="piq_textgen_")
        home = tempfile.mkdtemp(prefix="piq_home_")
        env = dict(os.environ, SGW_OFF="1", QT_QPA_PLATFORM="offscreen", HOME=home)
        env.pop("TERM", None)
        r = subprocess.run([PY, os.path.join(HERE, "py_session.py"), str(seed), flags],
                           input=data.encode(), cwd=work, env=env, capture_output=True, timeout=600)
        if r.returncode != 0:
            sys.exit(f"session {i} failed: {r.stderr.decode()[-800:]}")
        out = r.stdout.decode().replace(work, "@DIR@")
        log = ""
        p = os.path.join(work, LOGNAME)
        if os.path.exists(p):
            log = open(p, newline='').read()
        with open(base + ".in", "wb") as f:
            f.write(data.encode())
        with open(base + ".args", "w") as f:
            f.write(f"{seed} {flags}\n")
        with open(base + ".out", "w") as f:
            f.write(out)
        with open(base + ".log", "w") as f:
            f.write(log)
        shutil.rmtree(work)
        shutil.rmtree(home)
        print(i, seed, flags, len(data), len(out), len(log))


if __name__ == "__main__":
    main()
