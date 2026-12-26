# SPDX-License-Identifier: MPL-2.0
# This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
# distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
import json, math, os, subprocess, sys
from concurrent.futures import ThreadPoolExecutor

def run(bin_, openings, out, jobs, workers=6):
    done = {}
    if os.path.exists(out):
        for l in open(out):
            r = json.loads(l)
            done[(r["a"], r["b"], r["g"] // 2)] = done.get((r["a"], r["b"], r["g"] // 2), 0) + 1
    def one(j):
        a, b, games, off = j
        have = sum(1 for k in range(off, off + games // 2) if done.get((a, b, k)))
        if have >= games // 2:
            return
        env = dict(os.environ, PERSONA_OPENINGS=openings, PERSONA=a, PLAYER_B=b, PERSONA_GAMES=str(games),
                   OPENING_OFFSET=str(off), GAMES_OUT=out + ".part.%d" % abs(hash((a, b, off))))
        p = subprocess.run(["systemd-run", "--user", "--scope", "-q", "-p", "MemoryMax=16G", "nice", "-n", "19", bin_, "--nocapture"],
                           env=env, capture_output=True, text=True)
        line = [l for l in p.stderr.splitlines() if l.startswith("RUST")]
        sc = [l for l in p.stderr.splitlines() if l.startswith("SELFCAP")]
        print(line[0] + (" | " + sc[0] if sc else "") if line else "FAILED %s %s: %s" % (a, b, p.stderr[-300:]), flush=True)
        part = env["GAMES_OUT"]
        if os.path.exists(part):
            with open(out, "a") as f:
                f.write(open(part).read())
            os.remove(part)
    with ThreadPoolExecutor(workers) as ex:
        list(ex.map(one, jobs))

def fit(files):
    rows = []
    for f in files:
        rows += [json.loads(l) for l in open(f)]
    names = sorted({r["a"] for r in rows} | {r["b"] for r in rows})
    anchors = {n: float(n[4:]) for n in names if n.startswith("elo:")}
    for kv in filter(None, os.environ.get("ANCHORS", "").split(",")):
        k, v = kv.rsplit("=", 1)
        if k.strip() in names:
            anchors[k.strip()] = float(v)
    free = [n for n in names if n not in anchors]
    ix = {n: i for i, n in enumerate(free)}
    r = {n: 1500.0 for n in free}
    r.update(anchors)
    def p(x, y):
        return 1 / (1 + 10 ** (-(x - y) / 400))
    k = math.log(10) / 400
    for _ in range(200):
        g = [0.0] * len(free); h = [[0.0] * len(free) for _ in free]
        for w in rows:
            a, b, s = w["a"], w["b"], w["score_a"]
            pa = p(r[a], r[b]); d = s - pa; v = pa * (1 - pa) * k * k
            for n, sg in ((a, 1), (b, -1)):
                if n in ix:
                    g[ix[n]] += sg * k * d
            for n, sn in ((a, 1), (b, -1)):
                for m, sm in ((a, 1), (b, -1)):
                    if n in ix and m in ix:
                        h[ix[n]][ix[m]] -= sn * sm * v
        n = len(free)
        A = [row[:] + [-g[i]] for i, row in enumerate(h)]
        for i in range(n):
            A[i][i] -= 1e-6
        for i in range(n):
            piv = max(range(i, n), key=lambda t: abs(A[t][i])); A[i], A[piv] = A[piv], A[i]
            for t in range(n):
                if t != i:
                    f = A[t][i] / A[i][i]
                    A[t] = [x - f * y for x, y in zip(A[t], A[i])]
        step = [A[i][n] / A[i][i] for i in range(n)]
        for nme in free:
            r[nme] += max(-200, min(200, step[ix[nme]]))
        if max(abs(x) for x in step) < 1e-4:
            break
    n = len(free)
    M = [[-h[i][j] + (1e-9 if i == j else 0) for j in range(n)] + [1.0 if i == j else 0.0 for j in range(n)] for i in range(n)]
    for i in range(n):
        piv = max(range(i, n), key=lambda t: abs(M[t][i])); M[i], M[piv] = M[piv], M[i]
        pv = M[i][i]; M[i] = [x / pv for x in M[i]]
        for t in range(n):
            if t != i:
                f = M[t][i]; M[t] = [x - f * y for x, y in zip(M[t], M[i])]
    games = {n: 0 for n in names}; score = {n: 0.0 for n in names}
    for w in rows:
        games[w["a"]] += 1; games[w["b"]] += 1; score[w["a"]] += w["score_a"]; score[w["b"]] += 1 - w["score_a"]
    out = {}
    for nme in free:
        se = math.sqrt(max(M[ix[nme]][n + ix[nme]], 0))
        out[nme] = (r[nme], 1.96 * se, games[nme], score[nme])
        print("%-48s %6.0f +/- %3.0f   (%d games, %.1f pts)" % (nme, r[nme], 1.96 * se, games[nme], score[nme]))
    return out

if __name__ == "__main__":
    if sys.argv[1] == "run":
        run(sys.argv[2], sys.argv[3], sys.argv[4], json.load(open(sys.argv[5])), int(sys.argv[6]) if len(sys.argv) > 6 else 6)
    else:
        fit(sys.argv[2:])
