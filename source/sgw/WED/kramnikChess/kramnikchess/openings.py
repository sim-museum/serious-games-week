# SPDX-License-Identifier: MPL-2.0
# This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
# distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
from . import engine as E
from .game import BOOK_PLIES, book, strip_checks


def _find(board, turn, ep, san):
    for m in E.legal_moves(board, turn, ep):
        if strip_checks(E.san_of(board, m, ep)) == san:
            return m
    return None


def line(board, turn, ep, key, first, plies=5):
    out, b, t, e, k, san = [], board, turn, ep, key, first
    bk = book()
    while san and len(out) < plies:
        m = _find(b, t, e, san)
        if m is None:
            break
        out.append((m, san))
        b, e = E.apply_move(b, m), E.ep_after(m)
        t = E.opp(t)
        k = (k + " " + san).strip()
        if len(k.split()) >= BOOK_PLIES:
            break
        nxt = bk.get(k, {})
        san = max(nxt.items(), key=lambda kv: kv[1])[0] if nxt else None
    return out


def ranked(stats):
    return [(min(3, i + 1), san, n, pct) for i, (san, n, pct) in enumerate(stats)]


def line_text(moves, ply):
    parts = []
    for j, (_m, san) in enumerate(moves):
        p = ply + j
        if p % 2 == 0:
            parts.append("%d.%s" % (p // 2 + 1, san))
        elif j == 0:
            parts.append("%d...%s" % (p // 2 + 1, san))
        else:
            parts.append(san)
    return " ".join(parts)
