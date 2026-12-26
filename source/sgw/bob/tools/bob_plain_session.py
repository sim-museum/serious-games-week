#!/usr/bin/env python3
# SPDX-License-Identifier: MPL-2.0
# This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
# distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
import json, os, select, socket, sys, time

sock, out, side = sys.argv[1:4]
os.makedirs(out, exist_ok=True)
LOG = open(os.path.join(out, "session.log"), "w", buffering=1)
TSV = open(os.path.join(out, "session.tsv"), "w", buffering=1)
TSV.write("step\tcommand\topened\taction\tthen\twindow\n")
TRIG = os.environ.get("BOB_SHOT2D_TRIGGER")
RAID_S = int(os.environ.get("SESSION_RAID_S") or 240)
SPEED = os.environ.get("SESSION_SPEED") or "play"
SCREENS = ["enddayreview", "orders", "debrief", "rafdirectives", "lwdirectives", "intercept", "planresults", "briefing", "campdebrief",
           "squadlist", "geschwaderlist", "squadrondetails", "bases", "weather", "logbook", "targetlist", "missionfolder", "hostiles",
           "acalloc", "review", "mapfilter", "loadsave", "strip", "zoomlevel", "dossier", "route", "takeover"]
MODAL_OK = {"enddayreview": "continue", "orders": "continue", "debrief": "ok", "rafdirectives": "ok", "lwdirectives": "ok", "intercept": "ok",
            "planresults": "ok", "briefing": "back", "campdebrief": "map"}
def say(s): LOG.write("%.1f %s\n" % (time.time() - T0, s))
T0 = time.time()
try: os.unlink(sock)
except FileNotFoundError: pass
srv = socket.socket(socket.AF_UNIX); srv.bind(sock); srv.listen(1)
say("listening")
srv.settimeout(120)
c, _ = srv.accept(); say("connected")
rd = b""
cur = {"id": None, "name": None, "data": None}
seen = []
lines_in = []
modal_seen = []
eof = [False]

def send(o):
    line = json.dumps(o, separators=(",", ":")) + "\n"
    say("send " + line.strip()[:240]); c.sendall(line.encode())

def handle(m):
    if "hello" in m:
        send({"hello": {"from": "bob-screens", "version": 1, "screens": SCREENS}}); return
    if "screen" in m:
        name, sid, data = m["screen"], m["id"], m.get("data", {})
        say("open %s id=%d live=%s" % (name, sid, m.get("live")))
        seen.append((time.time(), name, sid))
        json.dump({"id": sid, "screen": name, "live": m.get("live", False), "data": data}, open(os.path.join(out, name + ".json"), "w"))
        if not m.get("live"):
            modal_seen.append(name)
            res = {"action": MODAL_OK.get(name, "ok")}
            if name == "intercept": res["dontshow"] = False
            send({"id": sid, "result": res}); return
        cur.update(id=sid, name=name, data=data); return
    if "update" in m:
        if m["id"] == cur["id"]:
            cur["data"] = m["update"]
            json.dump({"id": cur["id"], "screen": cur["name"], "live": True, "data": m["update"]}, open(os.path.join(out, cur["name"] + ".json"), "w"))
        return
    if "close" in m:
        say("close id=%d reason=%s" % (m["id"], m.get("reason")))
        if m["id"] == cur["id"]: cur.update(id=None, name=None, data=None)
        send({"id": m["id"], "closed": True}); return
    if "bye" in m: eof[0] = True

def pump(sec):
    global rd
    end = time.time() + sec
    while time.time() < end and not eof[0]:
        r, _, _ = select.select([c], [], [], 0.05)
        if not r: continue
        b = c.recv(1 << 20)
        if not b: eof[0] = True; return
        rd += b
        while b"\n" in rd:
            l, rd = rd.split(b"\n", 1)
            l = l.decode("utf-8", "replace").strip()
            if not l: continue
            say("recv " + l[:300]); lines_in.append(l)
            try: handle(json.loads(l))
            except Exception as e: say("bad line: %s" % e)

def wait_screen(pred, sec):
    end = time.time() + sec
    while time.time() < end and not eof[0]:
        if cur["name"] and pred(cur["name"]): return True
        pump(0.1)
    return bool(cur["name"] and pred(cur["name"]))

def event(ev):
    if cur["id"] is None: return False
    send({"id": cur["id"], "event": ev}); pump(0.8); return True

def close():
    if cur["id"] is None: return
    sid = cur["id"]; send({"id": sid, "result": {"action": "close"}})
    cur.update(id=None, name=None, data=None); pump(0.8)

def frame(name):
    if TRIG:
        open(TRIG + ".tmp", "w").write(name + "\n"); os.rename(TRIG + ".tmp", TRIG); pump(2.5)

OFFERS = []
def take_offer():
    d = cur["data"] or {}
    msg = " ".join(r.get("text", "") for r in form_rows(d) if r.get("label") == "Message")
    OFFERS.append(msg)
    if len(OFFERS) == 1: frame("%s_takeover" % side)
    record("take-over offer", "plain takeover", "Close (declines)", msg[:80], "plain")
    close()

def back_to_menu(limit=8):
    closed = []
    for _ in range(limit):
        if wait_screen(lambda n: True, 3) and cur["name"] == "takeover": take_offer(); continue
        if cur["name"] == "strip": return closed
        if cur["name"] and cur["name"] != "strip": closed.append(cur["name"]); close()
        elif not cur["name"]:
            send({"menu": {}}); pump(1.5)
    return closed

def rows(d, tab=None):
    if not d or "tabs" not in d: return []
    t = d["tabs"][d.get("tab", 0) if tab is None else tab]
    return t.get("rows", [])

def form_rows(d):
    return [r for s in (d or {}).get("sections", []) for r in s["rows"]]

STEP = [0]
def record(cmd, opened, action, then, window):
    STEP[0] += 1
    TSV.write("%d\t%s\t%s\t%s\t%s\t%s\n" % (STEP[0], cmd, opened, action, then, window)); say("STEP %d %s | %s | %s | %s | %s" % (STEP[0], cmd, opened, action, then, window))

def opened_after(name_before_ids, sec=4):
    end = time.time() + sec
    while time.time() < end and not eof[0]:
        if cur["name"] and cur["name"] != "strip" and cur["id"] not in name_before_ids: return cur["name"]
        pump(0.1)
    return None

def act_on(name):
    d = cur["data"] or {}
    if name == "acalloc":
        r = [x for x in form_rows(d) if x.get("kind") == "num"]
        if not r: return ("none (production paused)", "")
        v = min(r[0]["value"] + 1, r[0]["max"]); event({"kind": "set", "key": r[0]["key"], "value": v})
        nv = [x for x in form_rows(cur["data"]) if x.get("key") == r[0]["key"]]
        return ("set %s=%d" % (r[0]["key"], v), "update value=%s" % (nv[0]["value"] if nv else "?"))
    if name == "bases":
        if any(a["key"] == "tote" for a in d.get("actions", [])) and rows(d):
            rid = rows(d)[0]["id"]; event({"kind": "action", "key": "tote", "id": rid})
            return ("action tote id=%d" % rid, "the Tote Board (the game's graphic screen, kept)")
        event({"kind": "tab", "index": 1}); return ("tab 1", "read only")
    if name in ("squadlist", "geschwaderlist"):
        event({"kind": "filter", "key": "min_ac", "value": 1})
        rs = rows(cur["data"])
        if not rs: return ("filter min_ac=1", "no rows")
        ids = {cur["id"]}; event({"kind": "open", "id": rs[0]["id"]})
        n = opened_after(ids)
        if n == "squadrondetails":
            frame("%s_squadrondetails" % side)
            fr = [x for x in form_rows(cur["data"]) if x.get("key") == "group"]
            if fr: event({"kind": "set", "key": "group", "value": fr[0]["value"]})
            close(); back = wait_screen(lambda x: x == name, 4)
            return ("filter min_ac=1; open row %d" % rs[0]["id"], "plain squadrondetails (set group), Close -> %s back: %s" % (name, back))
        return ("filter min_ac=1; open row %d" % rs[0]["id"], "opened: %s" % n)
    if name == "weather":
        return ("none (read only)", "%d values" % len(rows(d)))
    if name == "review":
        event({"kind": "tab", "index": 2}); return ("tab 2", "read only")
    if name == "logbook":
        has = any(b.get("key") == "gamewin" for b in d.get("buttons", []))
        if has: event({"kind": "button", "key": "gamewin"}); frame("%s_logbook_gamewin" % side)
        return ("button gamewin" if has else "none (no rows)", "the game's Log Book shown (rename)" if has else "")
    if name == "targetlist":
        for _ in range(20):
            if rows(cur["data"] or {}, 0) or cur["name"] != "targetlist": break
            pump(0.2)
        d = cur["data"] or {}
        rs = rows(d, 0)
        if not rs: return ("none", "no rows")
        ids = {cur["id"]}; event({"kind": "open", "id": rs[0]["id"]})
        n = opened_after(ids)
        if n != "dossier": return ("open (Details) %d" % rs[0]["id"], "opened: %s" % n)
        frame("%s_dossier" % side)
        res = dossier_actions()
        return ("open (Details) %d" % rs[0]["id"], "plain dossier: " + res)
    if name == "missionfolder":
        rs = rows(d)
        if not rs: return ("none", "no raids yet")
        r0 = rs[0]; event({"kind": "open", "id": r0["id"]})
        if "route" in (r0.get("acts") or [a["key"] for a in d.get("actions", [])]):
            ids = {cur["id"]}; event({"kind": "action", "key": "route", "id": r0["id"]})
            n = opened_after(ids)
            if n == "route":
                frame("%s_route" % side)
                rr = rows(cur["data"])
                if rr: event({"kind": "open", "id": rr[0]["id"]})
                return ("open %d; action route" % r0["id"], "plain route (%d waypoints; open row 1: the game's waypoint window)" % len(rr))
            return ("open %d; action route" % r0["id"], "opened: %s" % n)
        return ("open %d" % r0["id"], "shown on the map")
    if name == "hostiles":
        rs = rows(d)
        if not rs: return ("none", "no raids")
        event({"kind": "open", "id": rs[0]["id"]})
        return ("open %d (Show on map)" % rs[0]["id"], "the raid chosen on the map (Authorize is played in the raid step)")
    if name == "mapfilter":
        event({"kind": "set", "key": "airfields", "value": False}); event({"kind": "set", "key": "airfields", "value": True})
        return ("set airfields off, on", "redrawn")
    if name == "loadsave":
        event({"kind": "action", "key": "save", "id": 0}); return ("action save 0", "the dialog closes after the save")
    if name == "zoomlevel":
        event({"kind": "set", "key": "defaultzoom", "value": 5}); return ("set defaultzoom=5", "")
    if name == "route":
        rr = rows(d)
        if rr: event({"kind": "open", "id": rr[0]["id"]})
        return ("open row 1", "")
    return ("none", "")

def dossier_actions():
    d = cur["data"] or {}
    out = []
    el = [x for x in form_rows(d) if x.get("key") == "element"]
    if el and len(el[0]["options"]) > 1: event({"kind": "set", "key": "element", "value": 1}); out.append("set element=1")
    keys = [b["key"] for b in d.get("buttons", [])]
    if "centre" in keys: event({"kind": "button", "key": "centre"}); out.append("button centre")
    sq = [x for x in form_rows(cur["data"]) if x.get("key") == "squadron"]
    if sq:
        ids = {cur["id"]}; event({"kind": "set", "key": "squadron", "value": 1})
        n = opened_after(ids)
        out.append("set squadron=1 -> %s" % n)
        if n == "squadrondetails":
            close(); out.append("details closed -> dossier back: %s" % wait_screen(lambda x: x == "dossier", 4))
    out.append("buttons: " + ",".join(keys))
    return "; ".join(out)

if not wait_screen(lambda n: n == "strip", 90):
    record("menu", "none", "", "the map menu never opened", "-"); sys.exit(1)
menu = cur["data"]
cmds = [k["key"] for k in menu.get("commands", [])]
say("menu commands: %s" % cmds)
frame("%s_menu" % side)
event({"kind": "button", "key": "pause"})
record("pause", "plain strip", "button pause", "date line: %s" % (cur["data"] or {}).get("date", ""), "plain")
for cmd in cmds:
    if cmd == "replay":
        record(cmd, "not played", "", "the game's full-screen Replay page (leaves the map)", "game page"); continue
    back_to_menu()
    if cur["name"] != "strip": record(cmd, "-", "", "the menu is not open", "-"); continue
    ids = {cur["id"]}
    event({"kind": "command", "key": cmd})
    n = opened_after(ids, 4)
    if not n:
        record(cmd, "no plain screen", "", "acts on the map or opens the game's window", "game" if cmd == "thumbnail" else "map")
        continue
    frame("%s_%s" % (side, n))
    try: a, then = act_on(n)
    except Exception as e: a, then = ("error", repr(e))
    record(cmd, "plain " + n, a, then, "plain")
    closed = back_to_menu()
    say("closed: %s" % closed)

back_to_menu()
def menu_cmd(cmd, want, sec=4):
    back_to_menu()
    ids = {cur["id"]}; event({"kind": "command", "key": cmd}); return opened_after(ids, sec) == want
def tape(key):
    back_to_menu(); event({"kind": "button", "key": key})

if side == "lw":
    ok = menu_cmd("targetlist", "targetlist")
    d = cur["data"] or {}
    can = any(a["key"] == "authorize" for a in d.get("actions", []))
    rs = rows(d, 0)
    before = set()
    if ok and can and rs:
        target = rs[min(2, len(rs) - 1)]
        ids = {cur["id"]}; event({"kind": "action", "key": "authorize", "id": target["id"]})
        n = opened_after(ids, 5)
        record("raid", "plain targetlist", "action authorize %d (%s)" % (target["id"], target["cells"][0]), "opened: %s" % n, "plain")
        mine = None
        if n == "missionfolder":
            frame("lw_raid_folder")
            for _ in range(10):
                rr = [r for r in rows(cur["data"]) if len(r["cells"]) > 6 and r["cells"][6] == target["cells"][0]]
                if rr: mine = rr[-1]["cells"][0]; break
                pump(0.3)
        say("my raid: %s" % mine)
    else:
        mine = None
        record("raid", "targetlist" if ok else "none", "authorize not offered" if ok else "", "", "-")
    tape(SPEED)
    t_end = time.time() + RAID_S; last = None; hist = []
    while time.time() < t_end and not eof[0]:
        pump(2)
        if menu_cmd("missionfolder", "missionfolder"):
            st = [(r["cells"][0], r["cells"][5] if len(r["cells"]) > 5 else "", r["cells"][6] if len(r["cells"]) > 6 else "") for r in rows(cur["data"]) if mine is None or r["cells"][0] == mine]
            if st != last: say("folder: %s" % st); last = st; hist.append(st[0][1] if st else "gone")
            if mine and st and st[0][1] and st[0][1].lower() not in ("planned", "planning", "readying"):
                record("raid clock", "plain missionfolder", "%s; the folder read every 2 s" % SPEED, "%s under way: %s (statuses seen: %s)" % (mine, st, hist), "plain")
                frame("lw_raid_underway"); break
            if mine and not st:
                record("raid clock", "plain missionfolder", SPEED, "%s left the folder (statuses seen: %s)" % (mine, hist), "plain"); break
    else:
        record("raid clock", "plain missionfolder", "%s %d s" % (SPEED, RAID_S), "last: %s (statuses seen: %s)" % (last, hist), "plain")
else:
    tape(SPEED)
    t_end = time.time() + RAID_S; done = False
    while time.time() < t_end and not eof[0] and not done:
        pump(10)
        if not menu_cmd("hostiles", "hostiles"): continue
        rs = [r for r in rows(cur["data"]) if "respond" in (r.get("acts") or ["respond"])]
        if not rs: continue
        say("hostiles: %s" % [r["cells"][:6] for r in rs])
        frame("raf_raid_hostiles")
        ids = {cur["id"]}; event({"kind": "action", "key": "respond", "id": rs[0]["id"]})
        n = opened_after(ids, 5)
        sq = [r["cells"][:4] for r in rows(cur["data"])] if n == "missionfolder" else []
        record("raid", "plain hostiles", "action respond %d (%s)" % (rs[0]["id"], " ".join(rs[0]["cells"][:3])), "opened: %s; squadrons: %s" % (n, sq[-3:]), "plain")
        if n == "missionfolder":
            frame("raf_raid_folder")
            fr = rows(cur["data"])
            if fr:
                r0 = fr[-1]; event({"kind": "open", "id": r0["id"]})
                ids = {cur["id"]}; event({"kind": "action", "key": "route", "id": r0["id"]})
                m = opened_after(ids)
                rr = rows(cur["data"]) if m == "route" else []
                if m == "route": frame("raf_route")
                record("raid route", "plain missionfolder", "open %s; action route" % r0["cells"][0], "opened: %s (%d waypoints)" % (m, len(rr)), "plain")
        done = True
    if not done: record("raid", "plain hostiles", "fast forward %d s" % RAID_S, "no raid to answer", "-")
TAIL = int(os.environ.get("SESSION_TAIL_S") or 0)
if TAIL:
    tape(SPEED); n0 = len(OFFERS); t_end = time.time() + TAIL
    while time.time() < t_end and not eof[0]:
        pump(1)
        if cur["name"] == "takeover": take_offer()
        elif cur["name"] != "strip": back_to_menu()
    record("clock runs on", "plain strip", "%s %d s" % (SPEED, TAIL), "take-over offers answered in the plain screen: %d" % (len(OFFERS) - n0), "plain")
tape("pause")
record("modal screens seen", ",".join(modal_seen) or "none", "", "", "plain" if modal_seen else "-")
say("done; screens opened: %s" % [n for _, n, _ in seen])
frame("%s_end" % side)
pump(2)
