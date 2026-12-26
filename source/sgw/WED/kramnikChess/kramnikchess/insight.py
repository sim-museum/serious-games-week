# SPDX-License-Identifier: MPL-2.0
# This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
# distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
from . import engine as E

VAL = {"p": 1, "n": 3, "b": 3, "r": 5, "q": 9, "k": 0}
NAME = {"p": "pawn", "n": "knight", "b": "bishop", "r": "rook", "q": "queen", "k": "king"}
SOURCES = {
    "silman": "Silman, How to Reassess Your Chess",
    "amateur": "Silman, The Amateur's Mind",
    "seirawan": "Seirawan & Silman, Winning Chess Strategies",
    "soltis": "Soltis, How to Choose a Chess Move",
    "aagaard": "Aagaard, Excelling at Positional Chess",
    "endings": "Müller & Lamprecht, Fundamental Chess Endings",
    "academy": "the Chessmaster Academy (Waitzkin)",
    "kramnik": "the Kramnik Academy (this app)",
}


def rc(i):
    return i >> 3, i & 7


def rank_of(i, colour):
    r = 8 - (i >> 3)
    return r if colour == "w" else 9 - r


def light(i):
    r, c = rc(i)
    return (r + c) % 2 == 0


def pieces(b, colour, kind=None):
    return [i for i in range(64) if b[i] and b[i][0] == colour and (kind is None or b[i][1] == kind)]


def attackers(b, sq, by):
    out = []
    for f in E.PAWN_FROM[by][sq]:
        if b[f] == by + "p":
            out.append(f)
    for f in E.KNIGHT_SQ[sq]:
        if b[f] == by + "n":
            out.append(f)
    for f in E.KING_SQ[sq]:
        if b[f] == by + "k":
            out.append(f)
    for rays, kinds in ((E.DIAG_RAYS[sq], "bq"), (E.ORTH_RAYS[sq], "rq")):
        for ray in rays:
            for f in ray:
                if b[f]:
                    if b[f][0] == by and b[f][1] in kinds:
                        out.append(f)
                    break
    return out


def _pawn_files(b, colour):
    files = {}
    for i in pieces(b, colour, "p"):
        files.setdefault(i & 7, []).append(i)
    return files


def _passed(b, i, colour):
    r, c = rc(i)
    ahead = range(r - 1, -1, -1) if colour == "w" else range(r + 1, 8)
    enemy = E.opp(colour) + "p"
    return not any(b[rr * 8 + cc] == enemy for rr in ahead for cc in (c - 1, c, c + 1) if 0 <= cc < 8)


def _backward(b, i, colour):
    r, c = rc(i)
    d = -1 if colour == "w" else 1
    own = colour + "p"
    behind_or_level = range(r, 8) if colour == "w" else range(0, r + 1)
    support = any(b[rr * 8 + cc] == own for rr in behind_or_level for cc in (c - 1, c + 1) if 0 <= cc < 8 and rr != r) \
        or any(b[r * 8 + cc] == own for cc in (c - 1, c + 1) if 0 <= cc < 8)
    nr = r + d
    if support or not (0 <= nr < 8):
        return False
    front = nr * 8 + c
    return any(b[f] == E.opp(colour) + "p" for f in E.PAWN_FROM[E.opp(colour)][front])


def _can_ever_be_hit_by_pawn(b, sq, by):
    r, c = rc(sq)
    rows = range(r + 1, 8) if by == "w" else range(0, r)
    return any(b[rr * 8 + cc] == by + "p" for rr in rows for cc in (c - 1, c + 1) if 0 <= cc < 8)


def features(b, turn):
    out = {}
    pawns_all = {c: _pawn_files(b, c) for c in "wb"}
    for c in "wb":
        o = E.opp(c)
        f = {}
        f["material"] = sum(VAL[b[i][1]] for i in pieces(b, c))
        bishops = pieces(b, c, "b")
        f["bishop_pair"] = len(bishops) >= 2 and len({light(i) for i in bishops}) == 2
        bad = []
        for i in bishops:
            same = [p for p in pieces(b, c, "p") if light(p) == light(i)]
            step = -8 if c == "w" else 8
            fixed = [p for p in same if 0 <= p + step < 64 and b[p + step] is not None]
            if len(same) >= 4 and len(fixed) >= 2:
                bad.append(i)
        f["bad_bishops"] = bad
        pf = pawns_all[c]
        f["isolated"] = [p for fl, ps in pf.items() for p in ps if fl - 1 not in pf and fl + 1 not in pf]
        f["doubled"] = [p for ps in pf.values() if len(ps) > 1 for p in ps]
        f["passed"] = [p for p in pieces(b, c, "p") if _passed(b, p, c)]
        f["backward"] = [p for p in pieces(b, c, "p") if p not in f["isolated"] and _backward(b, p, c)]
        files = sorted(pf)
        f["islands"] = sum(1 for k, fl in enumerate(files) if k == 0 or fl != files[k - 1] + 1)
        half = range(0, 32) if c == "w" else range(32, 64)
        f["space"] = [s for s in half if attackers(b, s, c)]
        home = {"w": (57, 62, 58, 61), "b": (1, 6, 2, 5)}[c]
        f["undeveloped"] = [s for s in home if b[s] in (c + "n", c + "b")]
        ks = next(iter(pieces(b, c, "k")), None)
        f["king"] = ks
        zone = ([ks] + list(E.KING_SQ[ks])) if ks is not None else []
        f["king_attacks"] = sorted({s for s in zone for _ in attackers(b, s, o)})
        f["king_attackers"] = sorted({a for s in zone for a in attackers(b, s, o) if b[a][1] != "k"})
        shield = []
        if ks is not None:
            kr, kc = rc(ks)
            d = -1 if c == "w" else 1
            for dr in (1, 2):
                for dc in (-1, 0, 1):
                    rr, cc = kr + d * dr, kc + dc
                    if 0 <= rr < 8 and 0 <= cc < 8 and b[rr * 8 + cc] == c + "p":
                        shield.append(rr * 8 + cc)
        f["shield"] = shield
        open_f = [fl for fl in range(8) if fl not in pawns_all["w"] and fl not in pawns_all["b"]]
        half_f = [fl for fl in range(8) if fl not in pf and fl in pawns_all[o]]
        f["open_files"], f["half_open"] = open_f, half_f
        f["rooks_on_files"] = [i for i in pieces(b, c, "r") + pieces(b, c, "q") if (i & 7) in open_f + half_f]
        seventh = 1 if c == "w" else 6
        f["seventh"] = [i for i in pieces(b, c, "r") if (i >> 3) == seventh]
        posts = []
        for s in range(64):
            rk = rank_of(s, c)
            if 4 <= rk <= 6 and 1 <= (s & 7) <= 6 and not _can_ever_be_hit_by_pawn(b, s, o) \
                    and any(b[p] == c + "p" for p in E.PAWN_FROM[c][s]) and not (b[s] and b[s][0] == o and b[s][1] == "p"):
                posts.append(s)
        f["outposts"] = posts
        f["knights_on_posts"] = [s for s in posts if b[s] == c + "n"]
        f["holes"] = [s for s in range(64) if rank_of(s, c) in (3, 4) and 2 <= (s & 7) <= 5
                      and not _can_ever_be_hit_by_pawn(b, s, c)]
        hang = []
        for i in pieces(b, c):
            if b[i][1] == "k":
                continue
            att = attackers(b, i, o)
            if not att:
                continue
            dfd = [a for a in attackers(b, i, c) if a != i]
            if not dfd or min(VAL[b[a][1]] or 99 for a in att) < VAL[b[i][1]]:
                hang.append(i)
        f["hanging"] = hang
        f["centre"] = [s for s in (27, 28, 35, 36) if attackers(b, s, c)]
        out[c] = f
    out["phase"] = "endgame" if sum(VAL[b[i][1]] for i in range(64) if b[i] and b[i][1] in "nbrq") <= 26 else \
        ("opening" if len(out["w"]["undeveloped"]) + len(out["b"]["undeveloped"]) >= 4 else "middlegame")
    out["turn"] = turn
    return out

def rows(fs):
    w, b = fs["w"], fs["b"]
    out = []

    def edge(a, c, more_is_better=True, tol=0):
        if abs(a - c) <= tol:
            return ""
        return ("w" if a > c else "b") if more_is_better else ("w" if a < c else "b")

    out.append(("material", "Material", "%d" % w["material"], "%d" % b["material"], edge(w["material"], b["material"])))
    out.append(("hanging", "Pieces in danger", _sqs(w["hanging"]) or "none", _sqs(b["hanging"]) or "none",
                edge(len(w["hanging"]), len(b["hanging"]), False)))
    out.append(("king", "King safety", "%d attacked, %d shield pawns" % (len(w["king_attacks"]),
                len(w["shield"])), "%d attacked, %d shield pawns" % (len(b["king_attacks"]), len(b["shield"])),
                edge(len(w["king_attacks"]) - len(w["shield"]), len(b["king_attacks"]) - len(b["shield"]), False, 1)))
    out.append(("development", "Development", _dev(w), _dev(b), edge(len(w["undeveloped"]), len(b["undeveloped"]),
                                                                     False)))
    out.append(("space", "Space", str(len(w["space"])), str(len(b["space"])),
                edge(len(w["space"]), len(b["space"]), tol=2)))
    out.append(("centre", "Centre", str(len(w["centre"])), str(len(b["centre"])),
                edge(len(w["centre"]), len(b["centre"]))))
    out.append(("bishops", "Bishops", _bish(w), _bish(b),
                edge(int(w["bishop_pair"]) - len(w["bad_bishops"]), int(b["bishop_pair"]) - len(b["bad_bishops"]))))
    weak = lambda f: len(f["isolated"]) + len(f["backward"]) + len(set(f["doubled"])) // 2
    out.append(("pawns", "Pawn weaknesses", _pawns(w), _pawns(b), edge(weak(w), weak(b), False)))
    out.append(("passed", "Passed pawns", _sqs(w["passed"]) or "none", _sqs(b["passed"]) or "none",
                edge(len(w["passed"]), len(b["passed"]))))
    out.append(("files", "Open files", _sqs(w["rooks_on_files"]) or "none",
                _sqs(b["rooks_on_files"]) or "none", edge(len(w["rooks_on_files"]), len(b["rooks_on_files"]))))
    out.append(("outposts", "Outposts", _sqs(w["knights_on_posts"]) or str(len(w["outposts"])),
                _sqs(b["knights_on_posts"]) or str(len(b["outposts"])),
                edge(len(w["knights_on_posts"]) * 2 + len(w["outposts"]), len(b["knights_on_posts"]) * 2
                     + len(b["outposts"]), tol=1)))
    return out


def _sqs(lst):
    return " ".join(E.sqname(i) for i in lst)


def _dev(f):
    n = len(f["undeveloped"])
    return "all out" if n == 0 else "%d at home" % n


def _bish(f):
    s = "pair" if f["bishop_pair"] else "%d" % (1 if f["bad_bishops"] or False else 0)
    parts = []
    if f["bishop_pair"]:
        parts.append("the pair")
    if f["bad_bishops"]:
        parts.append("bad on " + _sqs(f["bad_bishops"]))
    return ", ".join(parts) or "-"


def _pawns(f):
    parts = []
    if f["isolated"]:
        parts.append("isolated " + _sqs(f["isolated"]))
    if f["backward"]:
        parts.append("backward " + _sqs(f["backward"]))
    if f["doubled"]:
        parts.append("doubled " + _sqs(sorted(set(f["doubled"]))))
    return "; ".join(parts) or "sound (%d island%s)" % (f["islands"], "" if f["islands"] == 1 else "s")


def overlay(fs, key):
    me, them = fs["turn"], E.opp(fs["turn"])
    z = {}

    def put(squares, kind):
        for s in squares:
            z.setdefault(s, kind)
    m, t = fs[me], fs[them]
    if key == "hanging":
        put(m["hanging"], "danger"); put(t["hanging"], "safe")
    elif key == "king":
        put(m["king_attacks"], "danger"); put(t["king_attacks"], "safe")
    elif key == "development":
        put(m["undeveloped"], "danger"); put(t["undeveloped"], "safe")
    elif key == "space":
        put(m["space"], "own"); put(t["space"], "opp")
    elif key == "centre":
        put(set(m["centre"]) & set(t["centre"]), "contested")
        put(m["centre"], "own"); put(t["centre"], "opp")
    elif key == "bishops":
        put(m["bad_bishops"], "danger"); put(t["bad_bishops"], "safe")
    elif key == "pawns":
        put(m["isolated"] + m["backward"] + m["doubled"], "danger")
        put(t["isolated"] + t["backward"] + t["doubled"], "safe")
    elif key == "passed":
        put(m["passed"], "own"); put(t["passed"], "opp")
    elif key == "files":
        for fl in m["open_files"]:
            put([r * 8 + fl for r in range(8)], "contested")
        for fl in m["half_open"]:
            put([r * 8 + fl for r in range(8)], "own")
        for fl in t["half_open"]:
            put([r * 8 + fl for r in range(8)], "opp")
    elif key == "outposts":
        put(m["outposts"], "own"); put(t["outposts"], "opp")
    return z, []

def ideas(b, fs, best=None, threat=None):
    me, them = fs["turn"], E.opp(fs["turn"])
    m, t = fs[me], fs[them]
    side = "White" if me == "w" else "Black"
    out = []

    def add(title, text, src, zones=None, arrows=None):
        out.append((title, text, src, zones or {}, arrows or []))

    if threat is not None:
        piece = b[threat.frm]
        add("Their threat: %s" % E.sqname(threat.frm) + E.sqname(threat.to),
            "If it were their move they would play %s from %s to %s. Before your own plan, ask what their last move "
            "wants: parry it, or make a bigger threat of your own." % (NAME[piece[1]] if piece else "a piece",
                                                                     E.sqname(threat.frm), E.sqname(threat.to)),
            "academy", {threat.to: "danger"}, [(threat.frm, threat.to, "capture", "fat")])
    if m["hanging"]:
        add("Save the %s on %s" % (", ".join(NAME[b[i][1]] for i in m["hanging"]), _sqs(m["hanging"])),
            "Attacked and not defended enough. Move it, defend it, or trade it off first.", "soltis",
            {i: "danger" for i in m["hanging"]})
    if t["hanging"]:
        add("Their %s on %s is loose" % (", ".join(NAME[b[i][1]] for i in t["hanging"]), _sqs(t["hanging"])),
            "Look at captures and threats first: a loose piece is the first target.", "soltis",
            {i: "safe" for i in t["hanging"]})
    if best is not None and best.kind == "self":
        add("A self-capture is best here", "The engine's best move takes your own %s on %s. Kramnik chess allows it: "
            "it opens a line, frees a square or lets the king out." % (NAME[b[best.to][1]] if b[best.to] else "piece",
                                                                        E.sqname(best.to)), "kramnik",
            {best.to: "contested"}, [(best.frm, best.to, "defend", "fat")])
    if len(m["king_attacks"]) >= 3 and len(m["shield"]) <= 1:
        add("Your king is exposed", "%d squares round your king are under attack and few pawns cover it. Bring a "
            "defender back, or trade their most active attacker." % len(m["king_attacks"]), "seirawan",
            {s: "danger" for s in m["king_attacks"]})
    if len(t["king_attacks"]) >= 3 and len(t["shield"]) <= 1:
        add("Attack their king", "Their king has %d attacked squares round it and a thin shield. An attack needs more "
            "attackers than there are defenders: bring another piece." % len(t["king_attacks"]), "seirawan",
            {s: "safe" for s in t["king_attacks"]})
    if fs["phase"] == "opening" and m["undeveloped"]:
        add("Develop", "%d minor piece%s still at home (%s). Develop knights and bishops toward the centre before "
            "going after anything; one move per piece." % (len(m["undeveloped"]), "" if len(m["undeveloped"]) == 1
                                                         else "s", _sqs(m["undeveloped"])), "seirawan",
            {s: "danger" for s in m["undeveloped"]})
    if t["isolated"] or t["backward"]:
        tg = t["isolated"] + t["backward"]
        add("Target their weak pawn%s on %s" % ("" if len(tg) == 1 else "s", _sqs(tg)),
            "A pawn no other pawn can defend must be guarded by pieces. Fix it, blockade the square in front with a "
            "knight, then pile up on it.", "silman", {s: "safe" for s in tg})
    if m["passed"]:
        add("Push the passed pawn%s on %s" % ("" if len(m["passed"]) == 1 else "s", _sqs(m["passed"])),
            "Passed pawns must be pushed; a rook belongs behind it, and in the endgame the king escorts it.",
            "endings" if fs["phase"] == "endgame" else "seirawan", {s: "own" for s in m["passed"]})
    if t["passed"]:
        add("Blockade their passed pawn%s on %s" % ("" if len(t["passed"]) == 1 else "s", _sqs(t["passed"])),
            "Stop it on the square in front, best with a knight, then attack it.", "silman",
            {s: "opp" for s in t["passed"]})
    rooks = pieces(b, me, "r")
    free_files = [fl for fl in m["open_files"] + m["half_open"] if not any((i & 7) == fl for i in rooks)]
    if rooks and free_files and fs["phase"] != "opening":
        add("Rook to the %s-file" % "/".join(E.FILES[f] for f in free_files[:2]),
            "An open or half-open file is the rook's road into their camp, and the seventh rank is its target.",
            "seirawan", {r * 8 + fl: "own" for fl in free_files[:2] for r in range(8)})
    posts = [s for s in m["outposts"] if not b[s]]
    knights = pieces(b, me, "n")
    if posts and knights and not m["knights_on_posts"]:
        add("Knight to an outpost (%s)" % _sqs(posts[:3]),
            "A square no enemy pawn can attack, guarded by your pawn, is a permanent home for a knight.", "seirawan",
            {s: "own" for s in posts[:3]})
    if m["bishop_pair"] and not t["bishop_pair"]:
        add("Open the position for your bishops", "You have the two bishops: they want open lines, so open the "
            "position with pawn breaks and avoid locking the centre.", "silman")
    if m["bad_bishops"]:
        add("Your bad bishop on %s" % _sqs(m["bad_bishops"]),
            "Your pawns stand on its colour. Trade it, bring it outside the pawn chain, or move pawns to the other "
            "colour.", "seirawan", {s: "danger" for s in m["bad_bishops"]})
    if fs["phase"] == "endgame":
        add("Activate your king", "In the endgame the king is a strong piece: bring it to the centre, toward the "
            "pawns.", "endings", {m["king"]: "own"} if m["king"] is not None else {})
    if len(m["space"]) >= len(t["space"]) + 4:
        add("Use your space", "You control more of their half. Keep pieces on the board (the side with less room "
            "suffers from trades less), and prepare a break where you have most room.", "silman",
            {s: "own" for s in m["space"]})
    if not out:
        add("Improve your worst piece", "No urgent matter: find the piece that does least and give it a better "
            "square. Ask too what the opponent wants to do next (prophylaxis).", "aagaard")
    return out[:7]


def fen(b, turn, ep=None):
    rows_ = []
    for r in range(8):
        s, run = "", 0
        for c in range(8):
            p = b[r * 8 + c]
            if p is None:
                run += 1
                continue
            if run:
                s += str(run)
                run = 0
            s += p[1].upper() if p[0] == "w" else p[1]
        if run:
            s += str(run)
        rows_.append(s)
    return "%s %s - %s 0 1" % ("/".join(rows_), turn, E.sqname(ep) if ep is not None else "-")


def move_of(b, turn, ep, uci):
    if not uci or len(uci) < 4:
        return None
    frm = (8 - int(uci[1])) * 8 + E.FILES.index(uci[0])
    to = (8 - int(uci[3])) * 8 + E.FILES.index(uci[2])
    promo = uci[4] if len(uci) > 4 else None
    for m in E.legal_moves(b, turn, ep):
        if m.frm == frm and m.to == to and (m.promo or None) == promo:
            return m
    return None
