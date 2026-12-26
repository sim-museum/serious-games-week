#!/usr/bin/env python3
# SPDX-License-Identifier: MPL-2.0
# This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
# distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
# BUILD: python3 packaging/tools/tu_compare.py ORIG_TREE ORIG_BUILD NEW_TREE NEW_BUILD [JOBS]
import json
import os
import re
import shlex
import subprocess
import sys
from concurrent.futures import ThreadPoolExecutor


def units(tree, build):
    cc = json.load(open(os.path.join(build, "compile_commands.json")))
    out = {}
    for u in cc:
        args = u.get("arguments") or shlex.split(u["command"])
        args = [a.replace(tree.rstrip("/") + "/", "").replace(build.rstrip("/") + "/", "@BUILD@/") for a in args]
        full = os.path.normpath(os.path.join(u["directory"], u["file"]))
        if full.startswith(build.rstrip("/") + "/"):
            src = "@BUILD@/" + os.path.relpath(full, build)
        else:
            src = os.path.relpath(full, tree)
        out[src] = args
    return out


def prep(tree, build, args):
    a = []
    skip = False
    for x in args[1:]:
        if skip:
            skip = False
            continue
        if x in ("-o", "-MF", "-MT", "-MQ"):
            skip = True
            continue
        if x in ("-c", "-MD", "-MMD") or x.startswith("-g"):
            continue
        a.append(x.replace("@BUILD@/", build.rstrip("/") + "/"))
    cmd = [args[0]] + a + ["-E", "-P", "-w", "-D__LINE__=0", "-Wno-builtin-macro-redefined"]
    p = subprocess.run(cmd, cwd=tree, capture_output=True)
    if p.returncode:
        return None, p.stderr.decode("latin-1")[-300:]
    return re.sub(rb"\s+", b" ", p.stdout), None


def main():
    ot, ob, nt, nb = [os.path.abspath(x) for x in sys.argv[1:5]]
    jobs = int(sys.argv[5]) if len(sys.argv) > 5 else 8
    uo, un = units(ot, ob), units(nt, nb)
    if set(uo) != set(un):
        print("the two builds compile different units: %s" % sorted(set(uo) ^ set(un))[:10])
        return 1
    same = diff = fail = 0
    bad = []

    def one(src):
        a, ea = prep(ot, ob, uo[src])
        b, eb = prep(nt, nb, un[src])
        return src, a, b, ea or eb

    with ThreadPoolExecutor(jobs) as ex:
        for src, a, b, err in ex.map(one, sorted(uo)):
            if a is None or b is None:
                fail += 1
                bad.append("%s: preprocessing failed: %s" % (src, err))
            elif a == b:
                same += 1
            else:
                diff += 1
                bad.append("%s: differs" % src)
    print("translation units: %d, preprocessed output identical: %d, different: %d, failed: %d" % (len(uo), same, diff, fail))
    for b in bad[:40]:
        print("  " + b)
    return 0 if same == len(uo) else 1


if __name__ == "__main__":
    sys.exit(main())
