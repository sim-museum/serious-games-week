#!/usr/bin/env python3
# SPDX-License-Identifier: MPL-2.0
# This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
# distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
import collections
import json
import os
import random
import sys
import tempfile

KEEP = {k: os.environ.get(k) for k in ('BIQ_RS_FIXES', 'BIQ_RS_FIXES_OFF')}
HERE = os.path.dirname(os.path.abspath(__file__))
APP = os.path.join(HERE, '..', '..', 'bridgeIQ')
sys.path.insert(0, APP)
sys.path.insert(0, HERE)
TMP = tempfile.mkdtemp(prefix='check_fix_mc_', dir=os.path.expanduser('~/sgw/out'))
os.makedirs(TMP + '/empty')
os.environ['BIQ_LEARNED_INFER_DIR'] = TMP + '/empty'
os.environ['BIQ_PLAY_INFER_DIR'] = TMP + '/empty'
os.environ['BIQ_LEAD_SIM_BUDGET'] = '1e9'
os.environ['BIQ_BID_SIM_BUDGET'] = '1e9'
os.environ['BIQ_BID_SIM'] = '0'
import diff_play_a as A
import play_wire as PW
for k, v in KEEP.items():
    if v is None:
        os.environ.pop(k, None)
    else:
        os.environ[k] = v
from backend import biq_rs as rs
from backend import dds as _dds
from backend import engine as EN, partner_model

SYSTEMS_DIR = os.path.join(APP, 'backend', 'data', 'systems')
marker = os.sep + '.agent-notes' + os.sep + 'worktrees' + os.sep
cand = [os.path.join(HERE, '..', 'corpus', 'bid')]
if marker in HERE:
    cand.append(os.path.join(HERE.split(marker)[0], 'rust', 'corpus', 'bid'))
cdir = next(c for c in cand if os.path.isdir(c))
paths = A.corpus_files(cdir, [19])
py = EN.BridgeEngine(config_path=None, verbose=False)
rse = rs.RsEngine(SYSTEMS_DIR, str(partner_model._DATA), None, False)
LP, LR = TMP + '/py.log', TMP + '/rs.log'
cnt = {'py': collections.Counter(), 'rs': collections.Counter()}
same = n = 0
for board, info in A.gen_positions(paths, 6, 91, min_played=8):
    seat = info['to_play']
    cur = list(board.current_trick.cards) if board.current_trick is not None else []
    w = PW.board_to_wire(board)
    for side, p in (('py', LP), ('rs', LR)):
        if os.path.exists(p):
            os.remove(p)
    random.seed(n)
    os.environ['MC_DEBUG_LOG'] = LP
    try:
        a = py.get_mc_card_play(board, seat, cur or None, 8)
        a = a.action.code52() if hasattr(a.action, 'code52') else None
    except Exception:
        a = 'exc'
    rs.rust_random_seed(n)
    os.environ['MC_DEBUG_LOG'] = LR
    try:
        b = rse.get_mc_card_play(w, int(seat), [c.code52() for c in cur] or None, 8)
        b = b[1] if b[0] == 'card' or True else None
    except RuntimeError:
        b = 'exc'
    os.environ.pop('MC_DEBUG_LOG', None)
    for side, p in (('py', LP), ('rs', LR)):
        if os.path.exists(p):
            for line in open(p).read().splitlines():
                if line.startswith('sample-rejected'):
                    cnt[side][line] += 1
    n += 1
print(json.dumps({'positions': n, 'py': dict(cnt['py']), 'rs': dict(cnt['rs'])}))
