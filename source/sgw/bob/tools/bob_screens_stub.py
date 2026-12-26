#!/usr/bin/env python3
# SPDX-License-Identifier: MPL-2.0
# This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
# distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
import json, os, select, socket, sys, time

sock, log, mode = sys.argv[1:4]
OK = {"enddayreview": "continue", "orders": "continue", "debrief": "ok", "rafdirectives": "accept", "lwdirectives": "accept", "intercept": "ok",
      "planresults": "ok", "briefing": "fly", "campdebrief": "map",
      "squadlist": "close", "geschwaderlist": "close", "squadrondetails": "close", "bases": "close",
      "weather": "close", "logbook": "close", "targetlist": "close",
      "missionfolder": "close", "hostiles": "close", "acalloc": "close", "review": "close", "mapfilter": "close",
      "loadsave": "close", "strip": "close", "zoomlevel": "close", "dossier": "close", "route": "close", "takeover": "close"}
LIVE = ("squadlist", "geschwaderlist", "squadrondetails", "bases", "weather", "logbook", "targetlist",
        "missionfolder", "hostiles", "acalloc", "review", "mapfilter", "loadsave", "strip", "zoomlevel", "dossier", "route", "takeover")
if not os.environ.get("STUB_STRIP"): del OK["strip"]
EVENTS = []
for part in [x for x in os.environ.get("STUB_EVENTS", "").split(";") if x.strip()]:
    scr, js = (part.split("=", 1) if not part.lstrip().startswith("{") else (None, part))
    EVENTS.append((scr, json.loads(js)))
LIVE_MS = int(os.environ.get("STUB_LIVE_MS") or 1500) / 1000.0
out = open(log, "w", buffering=1)
def say(s): out.write(s + "\n")
try: os.unlink(sock)
except FileNotFoundError: pass
srv = socket.socket(socket.AF_UNIX); srv.bind(sock); srv.listen(1)
say("listening")
c, _ = srv.accept(); say("connected")
f = c.makefile("rwb", buffering=0)
ACTION = os.environ.get("STUB_ACTION")
FOR = os.environ.get("STUB_FOR")
ALLOWED = {"enddayreview": ["continue"], "orders": ["continue"], "debrief": ["ok"], "intercept": ["ok", "fly", "task", "decline"],
           "planresults": ["ok", "back"], "briefing": ["fly", "back", "config"], "campdebrief": ["map"]}
SETS = dict(kv.split("=", 1) for kv in os.environ.get("STUB_SETS", "").split(",") if "=" in kv)
def value(v):
    return True if v == "true" else False if v == "false" else int(v)
def answer(m):
    d = m.get("data", {})
    if m["screen"] in ("rafdirectives", "lwdirectives"):
        act = ACTION if ACTION in (["accept", "back"] if d.get("editable") else ["ok"]) else ("accept" if d.get("editable") else "ok")
        res = {"action": act}
        if act == "accept":
            s = {r["key"]: r["value"] for sec in d["sections"] for r in sec["rows"] if r["kind"] != "info" and not r.get("readonly")}
            s.update({k: value(v) for k, v in SETS.items()})
            res["settings"] = s
        return res
    if m["screen"] == "intercept":
        ds = os.environ.get("STUB_DONTSHOW")
        return {"action": ACTION if ACTION in ALLOWED["intercept"] else "ok", "dontshow": (ds == "true") if ds else bool(d.get("dontshow"))}
    if m["screen"] in LIVE: return {"action": "close"}
    if m["screen"] in ("planresults", "briefing"):
        a = ACTION
        if a and "=" in a: scr, a = a.split("=", 1); a = a if scr == m["screen"] else None
        res = {"action": a if a in ALLOWED[m["screen"]] else OK[m["screen"]]}
        if m["screen"] == "briefing":
            res["unit"] = int(SETS.get("unit", d.get("selected", 0))); res["seat"] = int(SETS.get("seat", d.get("seat", 0)))
        return res
    return {"action": OK[m["screen"]]}
DELAY = int(os.environ.get("STUB_DELAY") or 0) / 1000.0
def send(o):
    line = json.dumps(o, separators=(",", ":")) + "\n"; say("send " + line.strip()[:200]); f.write(line.encode())
state = {"closed_live": None}
def pump(sec, live_id=None):
    end = time.time() + sec
    while time.time() < end and state["closed_live"] != live_id or (live_id is None and False):
        r, _, _ = select.select([c], [], [], 0.05)
        if r:
            raw = f.readline()
            if not raw: state["eof"] = True; return
            if handle(raw.decode("utf-8").strip()): state["eof"] = True; return
SEEN = set()
def live_screen(m):
    first = m["screen"] not in SEEN; SEEN.add(m["screen"])
    for scr, e in (EVENTS if first or not os.environ.get("STUB_EVENTS_ONCE") else []):
        if scr in (None, m["screen"]):
            pump(0.3, m["id"])
            if state["closed_live"] == m["id"]: return
            send({"id": m["id"], "event": e}); pump(0.6, m["id"])
            if state["closed_live"] == m["id"]: return
    pump(LIVE_MS, m["id"])
    if state["closed_live"] != m["id"]: send({"id": m["id"], "result": {"action": "close"}})
    if m["screen"] == "strip" and os.environ.get("STUB_MENU_AFTER_MS") and not state.get("menu_sent"):
        state["menu_sent"] = True; pump(int(os.environ["STUB_MENU_AFTER_MS"]) / 1000.0, -1); send({"menu": {}})
def handle(line):
    say("recv " + line[:300])
    if os.environ.get("STUB_DUMP"):
        with open(os.environ["STUB_DUMP"], "a") as df: df.write(line.rstrip("\n") + "\n")
    m = json.loads(line)
    if "hello" in m:
        if mode == "badhello": send({"nothello": True}); return False
        send({"hello": {"from": "bob-screens", "version": 1, "screens": list(OK)}})
    elif "screen" in m:
        say("open %s id=%d" % (m["screen"], m["id"]))
        if m["screen"] in LIVE and mode == "ok": live_screen(m); return False
        if DELAY and mode == "ok": time.sleep(DELAY)
        if FOR and m["screen"] != FOR and mode in ("cancel", "silent", "error"):
            send({"id": m["id"], "result": answer(m)})
        elif mode == "ok": send({"id": m["id"], "result": answer(m)})
        elif mode == "cancel": send({"id": m["id"], "cancel": True})
        elif mode == "error": send({"id": m["id"], "error": {"code": "bad_data", "message": "stub"}})
    elif "update" in m:
        say("update id=%d" % m["id"])
    elif "close" in m:
        say("close id=%d reason=%s" % (m["id"], m.get("reason"))); state["closed_live"] = m["id"]; send({"id": m["id"], "closed": True})
    elif "bye" in m:
        return True
    return False
for raw in f:
    if handle(raw.decode("utf-8").strip()) or state.get("eof"): break
say("done")
