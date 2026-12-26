#!/usr/bin/env bash
# SPDX-License-Identifier: MPL-2.0
# This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
# distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
set -u
[ $# -ge 1 ] || { echo "usage: $0 <file.acmi> [...]"; exit 2; }
rc=0
for f in "$@"; do
  python3 - "$f" <<'PYEOF'
import sys,math,re
F=sys.argv[1]
t=None; tr={}
try: fh=open(F, errors='replace')
except Exception as e:
    print("%-34s INCONCLUSIVE: %s"%(F.split('/')[-1],e)); sys.exit(2)
for line in fh:
    line=line.strip()
    if line.startswith('#'):
        try: t=float(line[1:])
        except: pass
        continue
    m=re.match(r'^([0-9a-fA-F]+),T=([^,]*)', line)
    if not m or t is None or m.group(1)=='0': continue
    g=m.group(2).split('|')
    if len(g)<9: continue
    try: tr.setdefault(m.group(1),[]).append((float(g[5]),float(g[6]),float(g[7]),float(g[8])))
    except ValueError: pass
def ad(a,b): return (a-b+180)%360-180
raw=[];neg=[];hdg=[]
for oid,p in tr.items():
    for i in range(1,len(p)):
        du=p[i][1]-p[i-1][1]; dv=p[i][2]-p[i-1][2]
        if du*du+dv*dv < 4: continue                     # need real movement
        c=math.degrees(math.atan2(du,dv))%360
        if abs(math.sin(math.radians(c))) < 0.85: continue  # EAST-WEST only (see header)
        y=p[i][0]%360
        raw.append(abs(ad(y,c))); neg.append(abs(ad((360-y)%360,c))); hdg.append(abs(ad(p[i][3]%360,c)))
name=F.split('/')[-1]
if len(raw) < 50:
    print("%-34s INCONCLUSIVE: only %d east-west segments (need >=50) -- this sortie cannot "
          "discriminate; fly an east-west leg"%(name,len(raw)))
    sys.exit(2)
raw.sort(); neg.sort(); hdg.sort(); md=lambda a:a[len(a)//2]
mr,mn,mh=md(raw),md(neg),md(hdg)
# ALWAYS print both hypotheses. Reporting only "yaw matches course" is what hid the original bug.
print("%-34s E-W segs=%-6d  yaw_raw=%6.2f  yaw_negated=%6.2f  heading=%6.2f"%(name,len(raw),mr,mn,mh))
# ACMI-REF-1 (11-13): since T lon/lat are offsets from the header reference (the world is no longer mirrored over the pole),
# Tacview wants the COMPASS yaw; the negated form is what a regression looks like now.
if mr < mn and mr <= 10.0 and mh <= 10.0:
    print("%-34s   PASS: yaw is compass (Tacview-correct with offset lon/lat) and heading is true compass"%"")
    sys.exit(0)
if mn < mr:
    print("%-34s   FAIL: NEGATED yaw fits better -- an old-encoding track (before ACMI-REF-1) or a regression"%"")
    sys.exit(1)
print("%-34s   FAIL: neither hypothesis is clean (raw=%.2f heading=%.2f, want <=10)"%("",mr,mh))
sys.exit(1)
PYEOF
  r=$?
  case "$r" in
    1) rc=1 ;;
    2) [ "$rc" -eq 0 ] && rc=2 ;;
  esac
done
exit $rc
