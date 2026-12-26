#!/usr/bin/env python3
# SPDX-License-Identifier: MPL-2.0
"""Compare two VUT3 sim traces (tools/godot/sim_trace.gd's format; the Rust sim writes the same).

    trace_diff.py GODOT.bin RUST.bin [--context N]

Exit 0 when identical. Otherwise prints the first differing tick, every field that differs in it (with both
values), and which of the 7 RNG streams first moved apart, the usual pointer to the function at fault. Then exits 1.
"""
import struct
import sys

RNGS = ["rng", "body", "pull", "pose", "poach", "box", "deflect"]
PHASES = ["LINE_UP", "PULL", "PICKUP", "HOLD", "FLIGHT", "GOAL", "OVER", "DEAD"]


class Reader:
    def __init__(self, b):
        self.b, self.o = b, 0

    def take(self, fmt):
        v = struct.unpack_from("<" + fmt, self.b, self.o)
        self.o += struct.calcsize("<" + fmt)
        return v if len(v) > 1 else v[0]

    def s(self):
        n = self.take("H")
        v = self.b[self.o:self.o + n].decode("utf-8")
        self.o += n
        return v

    def done(self):
        return self.o >= len(self.b)


def records(path):
    b = open(path, "rb").read()
    if b[:4] != b"VUT3":
        sys.exit(f"{path}: not a VUT3 trace")
    r = Reader(b)
    r.o = 4
    while not r.done():
        rec = {}
        rec["tick"] = r.take("i")
        rec["clock"] = r.take("d")
        rec["phase"] = r.take("q")
        rec["phase_time"] = r.take("d")
        rec["offence"] = r.take("q")
        rec["score"] = (r.take("q"), r.take("q"))
        rec["holder"] = r.take("q")
        rec["thrower"] = r.take("q")
        for k in ("disc.pos", "disc.vel", "disc.normal", "disc.ang"):
            rec[k] = r.take("3f")
        rec["disc.time"] = r.take("d")
        rec["call"] = r.s()
        rec["calls_made"] = r.take("q")
        for n in RNGS:
            rec["rng." + n] = r.take("Q")
        for p in range(14):
            pre = f"p{p // 7}.{p % 7}."
            rec[pre + "pos"] = r.take("3f")
            rec[pre + "vel"] = r.take("3f")
            rec[pre + "goal"] = r.take("3f")
            rec[pre + "role"] = r.s()
            rec[pre + "timer"] = r.take("d")
            rec[pre + "energy"] = r.take("d")
            rec[pre + "air"] = r.take("d")
        rec["human"] = r.take("q")
        rec["flags"] = r.take("q")
        for n in ("completions", "turnovers", "goals", "hits", "misses"):
            rec["pr." + n] = r.take("q")
        rec["session_time"] = r.take("d")
        rec["practice"] = r.s()
        rec["wind"] = r.take("3f")
        rec["gust"] = r.take("d")
        for n in ("tp_turn", "tp_scores", "ttb_bits", "ttb_tries", "ttb_rounds", "ttb_changes", "ttb_todo"):
            rec[n] = r.take("q")
        rec["ttb_next_in"] = r.take("d")
        for n in ("ttb_done_n", "ttb_live_n", "pr_points_n"):
            rec[n] = r.take("q")
        rec["pr_points_sum"] = r.take("d")
        rec["tp_hits_total"] = r.take("q")
        rec["ttb_last"] = r.s()
        yield rec


def same(a, b):
    return struct.pack("<" + "d" * len(a), *a) == struct.pack("<" + "d" * len(b), *b) if isinstance(a, tuple) \
        else (a == b or (a != a and b != b))


def main():
    if len(sys.argv) < 3:
        sys.exit(__doc__)
    ga, ru = records(sys.argv[1]), records(sys.argv[2])
    n = 0
    for g, r in zip(ga, ru):
        diffs = [k for k in g if not same(g[k], r[k])]
        if diffs:
            print(f"first difference at tick {g['tick']} (clock {g['clock']!r}, phase {PHASES[g['phase']] if 0 <= g['phase'] < 8 else g['phase']}"
                  f", holder {g['holder']}, score {g['score']})")
            moved = [k for k in diffs if k.startswith("rng.")]
            if moved:
                print("  RNG streams apart: " + ", ".join(m[4:] for m in moved))
            for k in diffs[:40]:
                print(f"  {k}: godot {g[k]!r}  rust {r[k]!r}")
            if len(diffs) > 40:
                print(f"  ... {len(diffs) - 40} more fields")
            sys.exit(1)
        n += 1
    rest_g, rest_r = sum(1 for _ in ga), sum(1 for _ in ru)
    if rest_g or rest_r:
        print(f"identical for {n} ticks, then one trace is longer (godot +{rest_g}, rust +{rest_r})")
        sys.exit(1)
    print(f"identical: {n} ticks")


if __name__ == "__main__":
    main()
