#!/usr/bin/env python3
# SPDX-License-Identifier: MPL-2.0
# This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
# distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
import json
import os
import sys

sys.dont_write_bytecode = True
sys.path.insert(0, os.environ.get("KRAMNIK_ROOT", "/home/user/sgw/WED/kramnikChess"))
from kramnikchess import lc0_backend as L

root, cache = sys.argv[1], sys.argv[2]
L.ENGINE = os.path.join(root, "engine")
L.NETS = os.path.join(L.ENGINE, "nets")
L.CACHE = cache
ok = os.path.join(L.ENGINE, "lc0-kramnik-opencl")
bad = os.path.join(L.ENGINE, "lc0-kramnik-gpu")


def text():
    try:
        return open(cache).read()
    except OSError:
        return None


out = []
out.append(["works", L.works(ok, "opencl"), text()])
out.append(["cached", L.works(ok, "opencl"), text()])
out.append(["fresh", L.works(ok, "opencl", fresh=True), text()])
out.append(["bad", L.works(bad, "cuda-fp16"), text()])
open(cache, "w").write("garbage")
out.append(["corrupt", L.works(ok, "opencl"), text()])
os.rename(L.NETS, L.NETS + "_gone")
out.append(["nonet", L.works(ok, "opencl"), text()])
print(json.dumps(out))
