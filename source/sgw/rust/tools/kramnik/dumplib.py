# SPDX-License-Identifier: MPL-2.0
# This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
# distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
import hashlib
import json
import os
import sys

PKG = os.environ.get("KRAMNIK_PY", "/home/user/sgw/WED/kramnikChess")
sys.path.insert(0, PKG)
sys.dont_write_bytecode = True
os.environ["SGW_OFF"] = "1"
HERE = os.path.dirname(os.path.abspath(__file__))


def canon(obj):
    return json.dumps(obj, sort_keys=True, separators=(",", ":"), ensure_ascii=False)


def sha(obj):
    return hashlib.sha256(canon(obj).encode()).hexdigest()


def corpus():
    return [json.loads(l) for l in open(os.path.join(HERE, "corpus.jsonl"))]


def zl(z):
    return [[k, v] for k, v in sorted(z.items())]


def write(name, rows):
    with open(os.path.join(HERE, name), "w") as f:
        for r in rows:
            f.write(json.dumps(r, ensure_ascii=False) + "\n")
    print(name, len(rows))
