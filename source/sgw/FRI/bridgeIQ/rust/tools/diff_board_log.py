#!/usr/bin/env python3
# SPDX-License-Identifier: MPL-2.0
# This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
# distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
import contextlib
import importlib.util
import io
import json
import os
import shutil
import subprocess
import sys
import tempfile

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.abspath(os.path.join(HERE, '..'))
APP = os.path.abspath(os.path.join(ROOT, '..', 'bridgeIQ'))
sys.path.insert(0, APP)

from backend.models import BoardState, Card, Contract, Hand, Seat, Suit, Trick, Vulnerability


def load_logger():
    spec = importlib.util.spec_from_file_location('game_logger_under_test', os.path.join(APP, 'ui', 'game_logger.py'))
    m = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(m)
    return m


def to_board(rec):
    orig = {Seat(i): Hand(cards=[Card.from_code52(c) for c in rec['hands'][i]]) for i in range(4)}
    b = BoardState(board_number=rec['board'], dealer=Seat.from_char(rec['dealer']),
                   vulnerability=next(v for v in Vulnerability if v.value == rec['vul']), hands=orig)
    c = rec['contract']
    if c:
        b.contract = Contract(c['level'], Suit(c['suit']), c['doubled'], c['redoubled'], Seat(c['declarer']))
    b.tricks = [Trick(cards=[Card.from_code52(x) for x in t['cards']], leader=Seat(t['leader']),
                      winner=None if t['winner'] is None else Seat(t['winner'])) for t in rec['tricks']]
    b.declarer_tricks = rec['declarer_tricks']
    return b, orig


def variants(base):
    out = []
    for lvl, suit in ((1, 3), (3, 4), (4, 1), (6, 0), (7, 4), (5, 2)):
        for dbl, rdbl in ((False, False), (True, False), (False, True)):
            for decl in (0, 1):
                for made in range(14):
                    r = json.loads(json.dumps(base))
                    r['contract'] = {'level': lvl, 'suit': suit, 'doubled': dbl, 'redoubled': rdbl, 'declarer': decl}
                    r['declarer_tricks'] = made
                    r['board'] = base['board'] + 1 + len(out) % 16
                    r['dealer'] = 'NESW'[(r['board'] - 1) % 4]
                    r['vul'] = ['None', 'N-S', 'E-W', 'Both'][len(out) % 4]
                    out.append(r)
    return out


def mask(data):
    return b'\n'.join(b'.description.eng' if l.startswith(b'.description.eng') else l for l in data.split(b'\n'))


def main():
    argv = sys.argv[1:]
    nb = 6
    if '--boards' in argv:
        i = argv.index('--boards')
        nb = int(argv[i + 1])
        del argv[i:i + 2]
    out = argv[0] if argv else tempfile.mkdtemp(prefix='diff_board_log_')
    os.makedirs(out, exist_ok=True)
    exe = os.path.join(ROOT, 'target', 'release', 'examples', 'log_boards')
    sysd = os.path.join(APP, 'backend', 'data', 'systems')
    datad = os.path.join(APP, 'backend', 'data')
    played = os.path.join(out, 'played.jsonl')
    env = dict(os.environ, BIQ_RS_FIXES='0')
    subprocess.run([exe, 'play', played, str(nb), sysd, datad], check=True, env=env, stdout=subprocess.DEVNULL)
    recs = [json.loads(l) for l in open(played)]
    withc = [r for r in recs if r['contract']]
    allrecs = recs + (variants(withc[0]) if withc else [])
    allf = os.path.join(out, 'all.jsonl')
    with open(allf, 'w') as f:
        for r in allrecs:
            f.write(json.dumps(r) + '\n')
    eachf = os.path.join(out, 'each.jsonl')
    with open(eachf, 'w') as f:
        for r in allrecs[:8]:
            f.write(json.dumps(r) + '\n')
    py, rs = os.path.join(out, 'py'), os.path.join(out, 'rs')
    for d in (py, rs):
        shutil.rmtree(d, ignore_errors=True)
    gl = load_logger()
    with contextlib.redirect_stdout(io.StringIO()):
        lg = gl.GameLogger(log_dir=py)
        for r in allrecs:
            b, o = to_board(r)
            lg.log_hand(b, o)
        for r in allrecs[:8]:
            lg = gl.GameLogger(log_dir=py)
            b, o = to_board(r)
            lg.log_hand(b, o)
    subprocess.run([exe, 'write', allf, rs], check=True, env=env)
    subprocess.run([exe, 'each', eachf, rs], check=True, env=env)
    names = sorted(os.listdir(py))
    bad = 0
    if names != sorted(os.listdir(rs)):
        print('file lists differ', names, sorted(os.listdir(rs)))
        bad += 1
    for n in names:
        a = open(os.path.join(py, n), 'rb').read()
        b = open(os.path.join(rs, n), 'rb').read()
        if n.endswith('.bdl'):
            a, b = mask(a), mask(b)
        if a != b:
            bad += 1
            al, bl = a.split(b'\n'), b.split(b'\n')
            k = next((i for i in range(min(len(al), len(bl))) if al[i] != bl[i]), min(len(al), len(bl)))
            print(f'DIFF {n}: sizes {len(a)} v {len(b)}, first differing line {k}:\n  py {al[k:k + 1]}\n  rs {bl[k:k + 1]}')
        else:
            print(f'same {n} ({len(a)} bytes)')
    print(f'{len(allrecs)} records ({len(recs)} played, {len(allrecs) - len(recs)} variants), {len(names)} files, {bad} differences')
    sys.exit(1 if bad else 0)


if __name__ == '__main__':
    main()
