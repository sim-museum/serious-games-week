#!/usr/bin/env python3
# SPDX-License-Identifier: MPL-2.0
# This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
# distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
import json
import sys

log = open(sys.argv[1], "ab")
count = 0
for raw in sys.stdin.buffer:
    log.write(raw)
    log.flush()
    line = raw.decode().strip()
    if not line:
        continue
    q = json.loads(line)
    out = []
    if q.get("action") == "terminate":
        out.append({"action": "terminate", "id": q["id"], "terminateId": q["terminateId"]})
        out.append({"id": q["terminateId"], "isDuringSearch": False, "noResults": True, "turnNumber": 0})
    else:
        count += 1
        n = len(q["moves"])
        qid = q["id"]

        def res(partial, visits):
            return {
                "id": qid,
                "isDuringSearch": partial,
                "turnNumber": n,
                "moveInfos": [{"move": "D4", "visits": visits, "order": 0, "scoreLead": 0.5, "winrate": 0.5, "pv": ["D4"]}],
                "rootInfo": {"visits": visits, "scoreLead": 0.25, "winrate": 0.5},
            }

        if n % 7 == 6:
            out.append({"error": "Illegal move %d: D4" % (n - 1), "field": "moves", "id": qid})
        else:
            if n % 7 == 5:
                out.append({"warning": "Unusual position", "id": qid})
            if q["maxVisits"] >= 10_000_000:
                out += [res(True, 5), res(True, 9)]
            else:
                out += [res(True, 3), res(False, q["maxVisits"])]
        if count % 4 == 0:
            out.append({"foo": 1})
    for o in out:
        sys.stdout.write(json.dumps(o) + "\n")
        if len(out) and count % 4 == 0 and o is out[-1] and q.get("action") != "terminate":
            sys.stdout.write("this is not json\n")
    sys.stdout.flush()
