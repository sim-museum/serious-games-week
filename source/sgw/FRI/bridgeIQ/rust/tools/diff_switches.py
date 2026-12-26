#!/usr/bin/env python3
# SPDX-License-Identifier: MPL-2.0
# This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
# distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
import os
os.environ.setdefault('BIQ_RS_FIXES', '0')
import subprocess
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
CHILD = r'''
import os, sys, enum
sys.path.insert(0, sys.argv[1])
from backend import native_bidder as nb, biq_rs
bad = n = 0
for name, rs in biq_rs.nb_switches_dump():
    py = getattr(nb, name); n += 1
    if isinstance(py, bool): pys = 'true' if py else 'false'
    elif isinstance(py, str): pys = '"' + py + '"'
    elif isinstance(py, float): pys = repr(py)
    else: pys = str(py)
    if isinstance(py, float): same = float(rs) == py
    else: same = pys == rs
    if not same:
        bad += 1
        if bad <= 10: print('FAIL', name, 'python', pys, 'rust', rs)
print(n, 'switches', bad, 'mismatches'); sys.exit(1 if bad else 0)
'''
app = os.path.join(HERE, '..', '..', 'bridgeIQ')
src = open(os.path.join(app, 'backend', 'native_bidder.py'), encoding='utf-8').read()
import re
flip = {}
for m in re.finditer(r'os\.environ\.get\("(BIQ_[A-Z0-9_]+)", "([^"]*)"\) == "([^"]*)"', src):
    k, d, v = m.groups()
    flip[k] = 'x' if d == v else v
rc = 0
for label, env in (('default', {}), ('flipped', flip)):
    e = {k: v for k, v in os.environ.items() if not k.startswith('BIQ_')}
    e.update(env)
    print(label + ':', end=' ', flush=True)
    rc |= subprocess.run([sys.executable, '-c', CHILD, app], env=e).returncode
sys.exit(rc)
