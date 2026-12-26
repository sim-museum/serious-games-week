# SPDX-License-Identifier: MPL-2.0
# This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
# distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
from __future__ import annotations

import json
import math
import os
from pathlib import Path
from typing import Dict, List, Optional, Sequence

try:
    import numpy as np
except Exception:
    np = None

DIR = Path(os.environ.get("BIQ_LEARNED_INFER_DIR",
                          str(Path.home() / "bridge_data" / "learned_infer")))

N_BIDS = 35
TYPES = ["rival", "refprog", "biq", "other"]
SYSTEMS = ["RIVAL", "SAYC", "TwoOverOne", "Precision90M", "StandardAcol", "StandardFrench",
           "other", "unknown"]
OFF_BID = 0
OFF_DBL = OFF_BID + N_BIDS * 4
OFF_RDBL = OFF_DBL + N_BIDS * 4
OFF_POVER = OFF_RDBL + N_BIDS * 4
OFF_OPASS = OFF_POVER + N_BIDS * 4
OFF_DONE = OFF_OPASS + 4
OFF_NEXT = OFF_DONE + 1
OFF_DEALER = OFF_NEXT + 4
OFF_VUL = OFF_DEALER + 4
OFF_CARDS = OFF_VUL + 2
OFF_MYLEN = OFF_CARDS + 52
OFF_MYHCP = OFF_MYLEN + 56
OFF_TYPE = OFF_MYHCP + 38
OFF_SYS = OFF_TYPE + 12
N_FEAT = OFF_SYS + 2 * len(SYSTEMS)

GROUPS = [14, 14, 14, 14, 38]
GROUP_OFF = []
_o = 0
for _r in range(3):
    for _g in GROUPS:
        GROUP_OFF.append((_o, _o + _g))
        _o += _g
N_OUT = _o
HCP_OF_RANK = [4, 3, 2, 1] + [0] * 9


def call_code(bid) -> int:
    if isinstance(bid, str):
        s = bid.upper().strip().rstrip("~")
        if s in ("P", "PASS", "-", "--"):
            return 0
        if s in ("X", "DBL"):
            return 1
        if s in ("XX", "RDBL"):
            return 2
        lv = int(s[0])
        st = {"C": 0, "D": 1, "H": 2, "S": 3, "N": 4}[s[1]]
        return 3 + (lv - 1) * 5 + st
    if bid.is_pass:
        return 0
    if bid.is_double:
        return 1
    if bid.is_redouble:
        return 2
    st = {3: 0, 2: 1, 1: 2, 0: 3, 4: 4}[int(bid.suit)]
    return 3 + (bid.level - 1) * 5 + st


def sys_index(name: Optional[str]) -> int:
    if not name:
        return SYSTEMS.index("unknown")
    name = str(getattr(name, "name", name))
    return SYSTEMS.index(name) if name in SYSTEMS else SYSTEMS.index("other")


def active_features(calls: Sequence[int], dealer: int, viewer: int, vul_ns: bool, vul_ew: bool,
                    cards: Sequence[int], seat_types: Sequence[str], seat_sys: Sequence[Optional[str]],
                    done: Optional[bool] = None) -> List[int]:
    f = []
    last_bid = -1
    any_bid = False
    seat = dealer
    passes = 0
    for c in calls:
        r = (seat - viewer) % 4
        if c == 0:
            passes += 1
            if any_bid:
                f.append(OFF_POVER + last_bid * 4 + r)
            else:
                f.append(OFF_OPASS + r)
        elif c == 1:
            passes = 0
            if last_bid >= 0:
                f.append(OFF_DBL + last_bid * 4 + r)
        elif c == 2:
            passes = 0
            if last_bid >= 0:
                f.append(OFF_RDBL + last_bid * 4 + r)
        else:
            passes = 0
            last_bid = c - 3
            any_bid = True
            f.append(OFF_BID + last_bid * 4 + r)
        seat = (seat + 1) % 4
    if done is None:
        done = (any_bid and passes >= 3) or (not any_bid and passes >= 4)
    if done:
        f.append(OFF_DONE)
    else:
        f.append(OFF_NEXT + (seat - viewer) % 4)
    f.append(OFF_DEALER + (dealer - viewer) % 4)
    we_ns = viewer % 2 == 0
    if (vul_ns if we_ns else vul_ew):
        f.append(OFF_VUL)
    if (vul_ew if we_ns else vul_ns):
        f.append(OFF_VUL + 1)
    lens = [0, 0, 0, 0]
    hcp = 0
    for c in cards:
        f.append(OFF_CARDS + c)
        lens[c // 13] += 1
        hcp += HCP_OF_RANK[c % 13]
    for s in range(4):
        f.append(OFF_MYLEN + s * 14 + lens[s])
    f.append(OFF_MYHCP + hcp)
    for r in (1, 2, 3):
        t = seat_types[(viewer + r) % 4]
        f.append(OFF_TYPE + (r - 1) * 4 + (TYPES.index(t) if t in TYPES else 3))
    f.append(OFF_SYS + sys_index(seat_sys[viewer]))
    f.append(OFF_SYS + len(SYSTEMS) + sys_index(seat_sys[(viewer + 1) % 4]))
    return f


def targets(hands_by_seat: Sequence[Sequence[int]], viewer: int) -> List[int]:
    out = []
    for r in (1, 2, 3):
        h = hands_by_seat[(viewer + r) % 4]
        lens = [0, 0, 0, 0]
        hcp = 0
        for c in h:
            lens[c // 13] += 1
            hcp += HCP_OF_RANK[c % 13]
        out += lens + [hcp]
    return out

class MLP:

    def __init__(self, sizes=(N_FEAT, 512, 256, N_OUT), seed=0):
        rng = np.random.default_rng(seed)
        self.W, self.b = [], []
        for a, b in zip(sizes[:-1], sizes[1:]):
            self.W.append((rng.standard_normal((a, b)) * math.sqrt(2.0 / a)).astype(np.float32))
            self.b.append(np.zeros(b, np.float32))

    def params(self):
        return self.W + self.b

    def forward(self, X, keep=False):
        acts = [X]
        h = X
        for i, (W, b) in enumerate(zip(self.W, self.b)):
            h = h @ W + b
            if i < len(self.W) - 1:
                h = np.maximum(h, 0.0)
            acts.append(h)
        return (h, acts) if keep else h

    def save(self, path, meta=None):
        d = {f"W{i}": w for i, w in enumerate(self.W)}
        d.update({f"b{i}": b for i, b in enumerate(self.b)})
        d["meta"] = np.array(json.dumps(meta or {}))
        np.savez(path, **d)

    @classmethod
    def load(cls, path):
        z = np.load(path, allow_pickle=False)
        m = cls.__new__(cls)
        n = sum(1 for k in z.files if k.startswith("W"))
        m.W = [z[f"W{i}"] for i in range(n)]
        m.b = [z[f"b{i}"] for i in range(n)]
        m.meta = json.loads(str(z["meta"])) if "meta" in z.files else {}
        return m


def group_log_softmax(logits):
    out = []
    for a, b in GROUP_OFF:
        z = logits[:, a:b]
        z = z - z.max(axis=1, keepdims=True)
        out.append(z - np.log(np.exp(z).sum(axis=1, keepdims=True)))
    return out


_MODEL = None
_TRIED = False


def model():
    global _MODEL, _TRIED
    if not _TRIED:
        _TRIED = True
        p = DIR / "model.npz"
        if np is not None and p.exists():
            try:
                _MODEL = MLP.load(p)
            except Exception:
                _MODEL = None
    return _MODEL


def available() -> bool:
    return model() is not None


def runtime_seat_types() -> List[str]:
    t = ["refprog"] * 4
    spec = os.environ.get("BIQ_LEARNED_INFER_SEATS", "")
    for part in spec.split(","):
        if "=" in part:
            k, v = part.split("=", 1)
            k = k.strip().upper()[:1]
            if k in "NESW" and k:
                t["NESW".index(k)] = v.strip().lower()
    return t


_OVERRIDE_TYPES: Optional[List[str]] = None


def set_seat_types(types: Optional[Sequence[str]]) -> None:
    global _OVERRIDE_TYPES
    _OVERRIDE_TYPES = list(types) if types else None


_PROVIDER = None


def set_seat_provider(fn) -> None:
    global _PROVIDER
    _PROVIDER = fn


def types_from_players(players) -> List[str]:
    out = []
    for s in range(4):
        pl = next((v for k, v in players.items() if int(k) == s), None)
        kind = str(getattr(getattr(pl, "player_type", None), "value", "computer")).lower()
        name = str(getattr(pl, "name", "") or "").lower()
        if kind == "human":
            out.append("other")
        elif kind == "external":
            from .refprog import rival_names
            out.append("rival" if any(n in name for n in rival_names()) else "refprog")
        else:
            out.append("biq")
    return out


def seat_types() -> List[str]:
    if _OVERRIDE_TYPES:
        return list(_OVERRIDE_TYPES)
    if not os.environ.get("BIQ_LEARNED_INFER_SEATS", "").strip() and _PROVIDER is not None:
        try:
            t = _PROVIDER()
            if t and len(t) == 4:
                return [str(x).strip().lower() for x in t]
        except Exception:
            pass
    return runtime_seat_types()


def predict(calls, dealer: int, viewer: int, vul_ns: bool, vul_ew: bool, cards,
            types: Optional[Sequence[str]] = None, systems: Optional[Sequence[Optional[str]]] = None,
            done: Optional[bool] = None):
    m = model()
    if m is None:
        return None
    types = list(types) if types else seat_types()
    systems = list(systems) if systems else ["unknown"] * 4
    systems = [("RIVAL" if types[i] == "rival" else systems[i]) for i in range(4)]
    x = np.zeros((1, N_FEAT), np.float32)
    x[0, active_features([call_code(c) if not isinstance(c, int) else c for c in calls],
                         dealer, viewer, vul_ns, vul_ew, cards, types, systems, done=done)] = 1.0
    lp = group_log_softmax(m.forward(x))
    out = {}
    for r in (1, 2, 3):
        g = lp[(r - 1) * 5:(r - 1) * 5 + 5]
        out[r] = {"len": np.exp(np.concatenate([g[s] for s in range(4)], axis=0)),
                  "hcp": np.exp(g[4][0])}
    return out

def prior_tables(my_cards):
    mine = set(my_cards)
    unseen = [c for c in range(52) if c not in mine]
    n = len(unseen)
    lens = np.zeros((4, 14))
    for s in range(4):
        u = sum(1 for c in unseen if c // 13 == s)
        for k in range(0, min(13, u) + 1):
            if 13 - k <= n - u:
                lens[s, k] = math.comb(u, k) * math.comb(n - u, 13 - k)
        lens[s] /= lens[s].sum()
    pts = [HCP_OF_RANK[c % 13] for c in unseen if HCP_OF_RANK[c % 13] > 0]
    spots = n - len(pts)
    ways = np.zeros((len(pts) + 1, 38))
    ways[0, 0] = 1.0
    for p in pts:
        for j in range(len(pts) - 1, -1, -1):
            ways[j + 1, p:] += ways[j, :38 - p]
    hcp = np.zeros(38)
    for j in range(0, min(13, len(pts)) + 1):
        if 13 - j <= spots:
            hcp += ways[j] * math.comb(spots, 13 - j)
    hcp /= hcp.sum()
    return {"len": lens, "hcp": hcp}


def logratio_tables(pred, prior, eps=0.02, lo=-8.0, hi=6.0):
    out = {}
    for r, p in pred.items():
        tabs = []
        for key in ("len", "hcp"):
            q = np.maximum(prior[key], 1e-12)
            m = (1 - eps) * p[key] + eps * q
            tabs.append(np.clip(np.log(m) - np.log(q), lo, hi))
        out[r] = (tabs[0], tabs[1])
    return out


def layout_logratio(tables, layout: Dict[int, Sequence[int]], viewer: int, alpha: float = 1.0) -> float:
    tot = 0.0
    for r, (L, H) in tables.items():
        h = layout[(viewer + r) % 4]
        lens = [0, 0, 0, 0]
        hcp = 0
        for c in h:
            lens[c // 13] += 1
            hcp += HCP_OF_RANK[c % 13]
        tot += L[0, lens[0]] + L[1, lens[1]] + L[2, lens[2]] + L[3, lens[3]] + H[hcp]
    return alpha * tot


def sample_layouts(tables, my_cards, viewer: int, n: int, rng, burn: int = 400, thin: int = 12,
                   alpha: float = 1.0):
    mine = set(my_cards)
    unseen = [c for c in range(52) if c not in mine]
    rng.shuffle(unseen)
    hidden = [(viewer + r) % 4 for r in (1, 2, 3)]
    hands = {s: unseen[13 * i:13 * (i + 1)] for i, s in enumerate(hidden)}
    rel = {s: (s - viewer) % 4 for s in hidden}

    def seat_lr(s, h):
        L, H = tables[rel[s]]
        lens = [0, 0, 0, 0]
        hcp = 0
        for c in h:
            lens[c // 13] += 1
            hcp += HCP_OF_RANK[c % 13]
        return alpha * (L[0, lens[0]] + L[1, lens[1]] + L[2, lens[2]] + L[3, lens[3]] + H[hcp])

    cur = {s: seat_lr(s, hands[s]) for s in hidden}
    out = []
    steps = 0
    total = burn + n * thin
    while steps < total:
        a, b = rng.sample(hidden, 2)
        i, j = rng.randrange(13), rng.randrange(13)
        hands[a][i], hands[b][j] = hands[b][j], hands[a][i]
        na, nb_ = seat_lr(a, hands[a]), seat_lr(b, hands[b])
        d = na + nb_ - cur[a] - cur[b]
        if d >= 0 or rng.random() < math.exp(d):
            cur[a], cur[b] = na, nb_
        else:
            hands[a][i], hands[b][j] = hands[b][j], hands[a][i]
        steps += 1
        if steps > burn and (steps - burn) % thin == 0:
            out.append({s: list(h) for s, h in hands.items()})
    return out
