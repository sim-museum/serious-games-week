#!/usr/bin/env python3
# SPDX-License-Identifier: MPL-2.0
# This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
# distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
import random
import tempfile
from copy import deepcopy

from dumplib import *
os.environ["QT_QPA_PLATFORM"] = "offscreen"
HOME = tempfile.mkdtemp(prefix="kr-sgwplay-")
os.environ["HOME"] = HOME
from sgwplay import discovery, local, seats, beacon
from dataclasses import asdict

rnd = random.Random(20261204)
rows = []

TEXTS = ["", "   ", "host", "host:7778", "[::1]:99", "[::1]", "::1", "a:b", "h:0", "h:65535", "h:65536", " h : 12 ",
         "h:+5", "h:1_0", "h:1__0", "h:_1", "h:-1", "[v6]x", "[v6", "h:", ":5", "a:b:c", "127.0.0.1:47810", "[fe80::1]:8000",
         "  host:80  ", "h:99999999999999999999", "h:8 0", "[]:5", "[a]b:5", "h:1e3", "h:0x10", "localhost", "x:65535 ", "[::1]:"]
for t in TEXTS:
    for dp in (47810, 0):
        rows.append(dict(t="addr", text=t, dp=dp, v=list(discovery.parse_address(t, dp))))

RULESETS = {
    "kramnik": seats.Rules("kramnikchess", "Kramnik chess", ["White", "Black"], 47810, max_here=2, layout="shared"),
    "bridge": seats.Rules("bridgeiq", "bridgeIQ", ["North", "East", "South", "West"], 47811, ai_ok=False, min_humans=2),
    "go": seats.Rules("katrain", "Go", ["Black", "White", "Extra"], 47812, max_here=3, layout="shared", max_screens_shared=3,
                      min_humans=0),
}
rows.append(dict(t="defaults", v={k: seats.default_plan(r).to_json() for k, r in RULESETS.items()}))
DEVICES = ["keyboard", "/dev/input/js0", "/dev/input/js1", "/dev/input/js2", ""]


def rand_seat(i):
    kind = rnd.choice(("ai", "here", "here", "net"))
    dev = rnd.choice(DEVICES) if kind == "here" else rnd.choice(("", "", "/dev/input/js9"))
    return seats.Seat(i, kind, dev, rnd.choice((0, 0, 1, 2, 3)), rnd.choice(("", "", "Ann", "Zoë")))


def ambiguous(plan, pad_paths):
    here = plan.here()
    if plan.mode == "join":
        here = [seats.Seat(-1, "here", seats.KEYBOARD, 0)] + list(plan.extra)
    devices = [s.device for s in here]
    pads = set(d for d in devices if d != seats.KEYBOARD)
    msgs = set()
    for p in pads:
        if devices.count(p) > 1:
            msgs.add("dup")
        elif p and p not in pad_paths:
            msgs.add("unplugged")
    return len(msgs) > 1


skipped = 0
for k in range(450):
    rn = rnd.choice(list(RULESETS))
    rules = RULESETS[rn]
    n = len(rules.seat_names)
    plan = seats.Plan(rules.game, rnd.choice(("local", "host", "join")), [rand_seat(i) for i in range(n)],
                      address=rnd.choice(("", " ", "h:1", "host")), port=rnd.choice((0, 47810, 5)),
                      password=rnd.choice(("", "pw", "päss")), name=rnd.choice(("", "Bob")),
                      extra=[rand_seat(10 + i) for i in range(rnd.choice((0, 0, 1, 2)))])
    idx = lambda l: [plan.seats.index(s) if s in plan.seats else None for s in l]
    acc = dict(here=[s.index for s in plan.here()], main=getattr(plan.main_seat(), "index", None),
               window=[s.index for s in plan.window_seats()], child=[s.index for s in plan.child_seats()],
               humans=[s.index for s in plan.humans()])
    probs = []
    ok = True
    for ns in (1, 2, 3):
        for pp in ([], ["/dev/input/js0"], ["/dev/input/js0", "/dev/input/js1", "/dev/input/js2"]):
            if ambiguous(plan, pp):
                ok = False
                continue
            probs.append([ns, pp, seats.problems(plan, rules, ns, pp)])
    if not ok:
        skipped += 1
    acc["main_pos"] = next((i for i, s in enumerate(plan.seats) if s is plan.main_seat()), None)
    rows.append(dict(t="plan", rules=rn, text=plan.to_json(), acc=acc, probs=probs, ambiguous=not ok))

CASES = [seats.Plan("g", "host", [seats.Seat(0, "here", "keyboard")], port=1).to_json(), "{}", "[]", "nope", "",
         '{"game": "g"}', '{"game": "g", "mode": "join", "seats": [{"index": 1}], "extra": [{"index": 2, "kind": "here"}]}',
         '{"game": "g", "bogus": 1}', '{"game": "g", "seats": [{"index": 1, "colour": "x"}]}',
         '{"game": "g", "seats": [{"kind": "ai"}]}', '{"mode": "local"}', '{"game": "g", "seats": [1]}',
         '{"game": "g", "name": "Zoë \\u00e9 \\ud83d\\ude00"}']
for t in CASES:
    try:
        p = seats.Plan.from_json(t)
        v = ["ok", p.to_json()]
    except Exception as e:
        v = ["error", type(e).__name__]
    rows.append(dict(t="from_json", text=t, v=v))

PLAN = seats.Plan("kramnikchess", "host", [seats.Seat(0, "here", "keyboard"), seats.Seat(1, "net")], port=47900,
                  password="x").to_json()
for kind, content in (("text", PLAN), ("text", "  " + PLAN + " "), ("text", ""), ("text", "   "), ("text", "{bad"),
                      ("text", "/nonexistent/plan.json"), ("file", PLAN), ("file", "not json"),
                      ("file", '{"game": "g", "zzz": 1}')):
    if kind == "file":
        path = os.path.join(HOME, "plan.json")
        open(path, "w").write(content)
        os.environ["SGW_PLAN"] = path
    else:
        os.environ["SGW_PLAN"] = content
    p = seats.plan_from_env()
    rows.append(dict(t="env", kind=kind, content=content, v=None if p is None else p.to_json()))
os.environ.pop("SGW_PLAN", None)

r = RULESETS["kramnik"]
steps = []
steps.append(["load0", seats.load(r).to_json()])
p = seats.default_plan(r)
p.mode, p.password, p.name, p.seats[1].kind, p.seats[1].device = "host", "secret", "Zoë", "here", "/dev/input/js1"
seats.save(p)
steps.append(["saved", open(seats._path(r.game)).read()])
steps.append(["load1", seats.load(r).to_json()])
steps.append(["load_other_rules", seats.load(RULESETS["bridge"]).to_json()])
open(seats._path(r.game), "w").write("{broken")
steps.append(["load_broken", seats.load(r).to_json()])
open(seats._path(r.game), "w").write('{"game": "kramnikchess", "bogus": 1}')
steps.append(["load_bogus", seats.load(r).to_json()])
os.remove(seats._path(r.game))
os.environ["SGW_CHILD"] = "1"
seats.save(p)
steps.append(["child_saved", os.path.exists(seats._path(r.game))])
os.environ.pop("SGW_CHILD")
rows.append(dict(t="load_save", steps=steps))

ENVS = [{}, {"SGW_CHILD": ""}, {"SGW_CHILD": "1"}, {"SGW_CHILD": "1", "SGW_JOIN": "10.0.0.2:5000", "SGW_SEAT": "2", "SGW_SCREEN": "1",
                                                  "SGW_PAD": "/dev/input/js1", "SGW_NAME": "Ann", "SGW_PASSWORD": "pw"},
        {"SGW_CHILD": "1", "SGW_JOIN": "x:notaport", "SGW_SEAT": "two", "SGW_SCREEN": " 3 "},
        {"SGW_CHILD": "1", "SGW_JOIN": "hostonly", "SGW_SEAT": "", "SGW_SCREEN": "-2"},
        {"SGW_CHILD": "x", "SGW_JOIN": "  ", "SGW_SEAT": "+4"}, {"SGW_CHILD": "1", "SGW_JOIN": "[::1]:70000"},
        {"SGW_CHILD": "1", "SGW_JOIN": ":5"}, {"SGW_CHILD": "1", "SGW_JOIN": "h:0"}]
for env in ENVS:
    for dp in (47810, 0):
        for k in [k for k in os.environ if k.startswith("SGW_")]:
            del os.environ[k]
        os.environ.update(env)
        cr = local.child_role(dp)
        rows.append(dict(t="child", env=env, dp=dp, v=None if cr is None else asdict(cr)))
for k in [k for k in os.environ if k.startswith("SGW_")]:
    del os.environ[k]

INFOS = {"none": None, "kramnik": lambda: {"title": "Kramnik chess", "seats": 2, "free": 1, "joined": 1, "version": "1.2"},
         "override": lambda: {"sgw": 2, "name": "other", "extra": [1, 2]}, "empty": lambda: {}, "falsy": lambda: None}
for k, f in INFOS.items():
    for game, name, port in (("kramnikchess", "Zoë", 47810), ("g", "", "7"), ("g", 'q"uote\\', 80)):
        rows.append(dict(t="beacon", info=k, game=game, name=name, port=port, v=beacon.message(game, name, port, f).decode()))
print("skipped ambiguous problem sets:", skipped)
write("sgwplay.jsonl", rows)
