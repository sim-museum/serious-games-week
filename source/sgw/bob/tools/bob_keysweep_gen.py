#!/usr/bin/env python3
# SPDX-License-Identifier: MPL-2.0
# This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
# distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
import os, re, sys
HOLD = {'EXITKEY','EJECTPILOT','PAUSEKEY','KEY_CONFIGMENU','GOTOMAPKEY','ACCELKEY','ACCELKEY2','SUICIDE'}
MOD = {0: 0, 2: 0x38, 3: 0x1D, 4: 0x2A}
idx = {}
for ln in open(sys.argv[2], encoding='latin-1'):
    m = re.match(r'^(?:/\*\*/)?\s*KeyName\(\s*(\d+)\s*,\s*(\w+)', ln)
    if m and int(m.group(1)) not in idx: idx[int(m.group(1))] = m.group(2)
t = int(sys.argv[3]) if len(sys.argv) > 3 else 15000
step = int(sys.argv[4]) if len(sys.argv) > 4 else 600
out, mp = [], []
skip = int(os.environ.get('SKIP', '0')); nb = 0
for ln in open(sys.argv[1]):
    m = re.match(r'^0x([0-9A-Fa-f]+),(\d+),(\d+)', ln)
    if not m: continue
    sc, st, val = int(m.group(1), 16), int(m.group(2)), int(m.group(3))
    name = idx.get(val >> 1, 'value_%d' % val)
    if st not in MOD or sc >= 0x100 or name.startswith('KeySrc_') or name in HOLD: continue
    nb += 1
    if nb <= skip: continue
    out.append('%d,0x%02x,0x%02x' % (t, sc, MOD[st])); mp.append('%d\t0x%02x\tstate%d\t%s' % (t, sc, st, name)); t += step
print(';'.join(out))
open(sys.argv[5] if len(sys.argv) > 5 else '/dev/stderr', 'w').write('\n'.join(mp) + '\n')
