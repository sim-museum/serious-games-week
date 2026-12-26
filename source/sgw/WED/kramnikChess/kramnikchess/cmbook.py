# SPDX-License-Identifier: MPL-2.0
# This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
# distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
import os
import struct

from . import engine as E
from .game import strip_checks


def _square(s):
    return (7 - s // 8) * 8 + s % 8


def read_obk(path, max_plies=24):
    with open(path, "rb") as f:
        data = f.read()
    if data[:4] == b"BOO!":
        n, off = struct.unpack_from("<I", data, 4)[0], 12
    elif data[:4] == b"UGWS":
        n, off = struct.unpack_from("<H", data, 4)[0], 8
    else:
        return None
    if off + 2 * n > len(data):
        return None
    book = {}

    def count(line):
        for k in range(len(line)):
            node = book.setdefault(" ".join(san for san, _ in line[:k]), {})
            san, w = line[k]
            node[san] = node.get(san, 0) + w
    start = (E.init_board(), "w", None, [], False)
    cur, pending = start, []
    for i in range(n):
        b0, b1 = data[off + 2 * i], data[off + 1 + 2 * i]
        board, turn, ep, line, dead = cur
        if not b0 & 0x40:
            pending.append(cur)
        frm, to = _square(b0 & 63), _square(b1 & 63)
        if not dead and len(line) < max_plies:
            m = next((m for m in E.legal_moves(board, turn, ep) if m.frm == frm and m.to == to and m.kind != "self"
                      and m.promo in (None, "q")), None)
            if m is None:
                cur = (board, turn, ep, line, True)
            else:
                san = strip_checks(E.san_of(board, m, ep))
                cur = (E.apply_move(board, m), E.opp(turn), E.ep_after(m), line + [(san, b1 >> 6)], False)
        else:
            cur = (board, turn, ep, line, True)
        if b0 & 0x80:
            count(cur[3])
            if not pending:
                break
            cur = pending.pop()
    return book


def find_book(directory, name):
    d = os.path.join(directory, "Data", "Opening Books")
    if not name or not os.path.isdir(d):
        return None
    for f in os.listdir(d):
        if f.lower() == name.lower():
            return os.path.join(d, f)
    return None


def _cm_square(name):
    if len(name) == 2 and name[0] in "abcdefgh" and name[1] in "12345678":
        return (8 - int(name[1])) * 8 + "abcdefgh".index(name[0])
    return None


def _markup(text):
    import re
    squares, arrows = [], []
    for kind, body in re.findall(r"\{([A-Z]):?([^}]*)\}", text):
        if kind == "H":
            squares += [s for s in (_cm_square(body[i:i + 2]) for i in range(0, len(body) - 1, 2)) if s is not None]
        elif kind in "SA":
            sq = re.findall(r"[a-h][1-8]", body)
            if len(sq) >= 2:
                a, b = _cm_square(sq[0]), _cm_square(sq[1])
                if a is not None and b is not None:
                    arrows.append((a, b))
    plain = re.sub(r"\{[^}]*\}:?", " ", text)
    plain = re.sub(r"^\s*:\s*", "", re.sub(r"\s+", " ", plain)).strip()
    return plain, squares, arrows


def read_comments(path, max_plies=24):
    with open(path, "rb") as f:
        data = f.read()
    if data[:4] == b"BOO!":
        n, off = struct.unpack_from("<I", data, 4)[0], 12
    elif data[:4] == b"UGWS":
        n, off = struct.unpack_from("<H", data, 4)[0], 8
    else:
        return None
    lines = {}
    cur, pending = (E.init_board(), "w", None, [], False), []
    for i in range(min(n, (len(data) - off) // 2)):
        b0, b1 = data[off + 2 * i], data[off + 1 + 2 * i]
        board, turn, ep, line, dead = cur
        if not b0 & 0x40:
            pending.append(cur)
        frm, to = _square(b0 & 63), _square(b1 & 63)
        if not dead and len(line) < max_plies:
            m = next((m for m in E.legal_moves(board, turn, ep) if m.frm == frm and m.to == to and m.kind != "self"
                      and m.promo in (None, "q")), None)
            if m is None:
                cur = (board, turn, ep, line, True)
            else:
                san = strip_checks(E.san_of(board, m, ep))
                cur = (E.apply_move(board, m), E.opp(turn), E.ep_after(m), line + [san], False)
                lines[i + 1] = " ".join(cur[3])
        else:
            cur = (board, turn, ep, line, True)
        if b0 & 0x80:
            if not pending:
                break
            cur = pending.pop()
    recs, p = {}, off + 2 * n
    while p + 6 <= len(data):
        idx, head = struct.unpack_from("<IH", data, p)
        if not head & 0x8000:
            break
        size, kind = head & 0xFF, (head >> 8) & 0x7F
        chunk = data[p + 6:p + 6 + size].decode("cp1252", errors="replace")
        p += 6 + size
        r = recs.setdefault(idx, {"eco": "", "name": "", "raw": ""})
        if kind == 2:
            r["eco"] = chunk.strip()
        elif kind == 0:
            r["name"] = _markup(chunk)[0].strip().rstrip(".").strip()
        elif kind == 1:
            r["raw"] += chunk
    out = {}
    for idx, r in recs.items():
        key = lines.get(idx)
        if key is None:
            continue
        text, squares, arrows = _markup(r["raw"])
        out[key] = {"eco": r["eco"], "name": r["name"], "text": text, "squares": squares, "arrows": arrows}
    return out
