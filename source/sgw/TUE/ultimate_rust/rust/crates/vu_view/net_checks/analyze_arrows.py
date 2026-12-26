#!/usr/bin/env python3
# SPDX-License-Identifier: MPL-2.0
# This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
# distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
import sys, os, re, math, statistics as st

host, join = sys.argv[1], sys.argv[2]
SA, MA, send = {}, {}, {}


def arrows(f):
    return {int(x.split(':')[0]): tuple(map(float, x.split(':')[1].split(','))) for x in f[2:]}


for l in open(host):
    if l.startswith('[sarr]'):
        f = l.split()
        SA[int(f[1].split('=')[1])] = arrows(f)
    elif l.startswith('[send]'):
        m = re.match(r'\[send\] tick=(\d+) wall_ms=([\d.]+) bytes=(\d+)', l)
        send[int(m[1])] = int(m[3])
for l in open(join):
    if l.startswith('[marr]'):
        f = l.split()
        MA[int(f[1].split('=')[1])] = arrows(f)

import bisect
ST = sorted(send)
def snap_of(t):
    k = bisect.bisect_right(ST, t)
    return ST[k - 1] if k else None
MA = {t: v for t, v in ((snap_of(t), v) for t, v in MA.items()) if t is not None}

jt = range(0, 7) if os.environ.get('JOIN_TEAM') == '0' else range(7, 14)
seen = [t for t in MA if t in SA]
bad = [t for t in seen if set(MA[t]) != set(SA[t])]
unknown = [t for t in MA if t not in SA]
diff = max([math.hypot(MA[t][i][0] - SA[t][i][0], MA[t][i][1] - SA[t][i][1]) for t in seen for i in MA[t] if i in SA[t]] or [0.0])
own = [t for t in seen if any(i in jt for i in MA[t])]
extra = sum(1 + 5 * len(SA[t]) for t in send if t in SA)
before = (sum(send.values()) - extra) / max(1, len(send))
after = st.mean(send.values()) if send else 0.0
print(f'arrows: host sent {len(SA)} snapshots with arrows; the joiner showed {len(seen)} of them (ticks with arrows > 0), '
      f"{len(own)} on the joiner's own team; id-set mismatches {len(bad)}, arrows the host never sent {len(unknown)}, "
      f'largest end difference {diff * 100:.2f} cm')
print(f'snapshot bytes mean before the arrows {before:.1f} (this run minus the arrow bytes), after {after:.1f}')
if not seen or bad or unknown or diff > 0.02 or (os.environ.get('JOIN_TEAM') == '0' and not own):
    print('ARROWS: FAIL')
    sys.exit(1)
print('ARROWS: ok')
