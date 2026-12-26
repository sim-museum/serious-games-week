# SPDX-License-Identifier: MPL-2.0
# This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
# distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
import random

from common import *

NGAMES = 160
NKO = 40
SIZES = [(5, 5), (5, 5), (7, 7), (7, 7), (9, 9), (9, 9), (9, 9), (13, 13), (19, 19), (7, 5), (13, 9), (11, 11)]
RULES = ["japanese", "chinese", "tromp-taylor", "new zealand", "korean", "aga", "jp", "TT", '{"suicide":true,"ko":"SIMPLE"}']
KOMI = ["6.5", "7.5", "0.5", "5.5", "0", "7"]


def classify(e):
    m = str(e)
    if m.startswith("Move"):
        return "outside"
    return m


def sgfc(c, sx, sy):
    return Move(c).sgf((sx, sy))


def main():
    rng = random.Random(20261130)
    rows = []
    for gi in range(NGAMES + NKO):
        ko = gi >= NGAMES
        sx, sy = (9, 9) if ko else (SIZES[gi % len(SIZES)] if gi % 3 else rng.choice(SIZES))
        sz = str(sx) if sx == sy else f"{sx}:{sy}"
        ru = RULES[rng.randrange(len(RULES))]
        props = {"GM": 1, "FF": 4, "SZ": sz, "KM": rng.choice(KOMI), "RU": ru}
        ha = 0
        if ko:
            props['RU'] = rng.choice(['japanese', 'chinese', 'tromp-taylor', 'new zealand'])
        if not ko and sx == sy and sx >= 9 and rng.random() < 0.2:
            ha = rng.choice([2, 3, 4, 5, 6, 9])
            props["HA"] = ha
        root = GameNode(properties=props)
        if ko:
            root.set_property('AB', ['cd', 'dc', 'de'])
            root.set_property('AW', ['dd', 'ec', 'ee', 'fd'])
            root.set_property('PL', 'B')
        elif not ha and rng.random() < 0.3:
            for pl in ("AB", "AW"):
                pts = {(rng.randrange(sx), rng.randrange(sy)) for _ in range(rng.randrange(1, 4))}
                root.set_property(pl, sorted({sgfc(c, sx, sy) for c in pts}))
            if rng.random() < 0.2:
                root.set_property("PL", "W")
        g = None
        try:
            g = new_base_game(root)
        except Exception:
            root.clear_property("AB")
            root.clear_property("AW")
            g = new_base_game(root)
        init = {k: [str(v) for v in vs] for k, vs in g.root.properties.items()}
        if ha:
            init.pop("AB", None)
        ops = []
        nops = 90 if sx * sy < 100 else 140
        for _ in range(nops):
            r = rng.random()
            cn = g.current_node
            if ko and len(ops) < 2:
                r = 0.0
            if r < 0.80:
                stones = g.stones
                if stones and rng.random() < 0.8:
                    s = rng.choice(stones).coords
                    dx, dy = rng.choice([(-1, 0), (1, 0), (0, -1), (0, 1), (1, 1), (-1, -1)])
                    c = (s[0] + dx, s[1] + dy)
                    if rng.random() < 0.02:
                        c = (rng.choice([-1, sx]), rng.randrange(sy))
                else:
                    c = (rng.randrange(sx), rng.randrange(sy))
                pl = cn.next_player if rng.random() < 0.9 else Move.opponent_player(cn.next_player)
                if ko and len(ops) < 2:
                    c, pl = [((4, 5), 'B'), ((3, 5), 'W')][len(ops)]
                mv = Move(c, player=pl)
                if rng.random() < 0.05:
                    mv = Move(None, player=pl)
                ik = rng.random() < 0.1
                op = {"op": "play", "pl": mv.player, "gtp": "pass" if mv.is_pass else None, "x": None if mv.is_pass else c[0], "y": None if mv.is_pass else c[1], "ik": ik}
                try:
                    g.play(mv, ignore_ko=ik)
                    op["res"] = "ok"
                except IllegalMoveException as e:
                    op["res"] = classify(e)
            elif r < 0.88:
                n = rng.choice([1, 1, 2, 3, "branch", "main-branch"])
                op = {"op": "undo", "n": n}
                g.undo(n)
                op["res"] = "ok"
            elif r < 0.93:
                n = rng.choice([1, 2])
                op = {"op": "redo", "n": n}
                g.redo(n)
                op["res"] = "ok"
            elif r < 0.96:
                n = rng.choice([1, 2])
                op = {"op": "take_back", "n": n}
                g.take_back(n)
                op["res"] = "ok"
            else:
                kind = rng.choice(["AB", "AW", "AE", "AB"])
                pts = sorted({sgfc((rng.randrange(sx), rng.randrange(sy)), sx, sy) for _ in range(rng.randrange(1, 3))})
                op = {"op": "setup", "key": kind, "pts": pts}
                old = g.current_node
                node = GameNode(parent=old, properties={kind: pts})
                try:
                    g.set_current_node(node)
                    op["res"] = "ok"
                except Exception:
                    old.children.remove(node)
                    g.set_current_node(old)
                    continue
            op["h"] = state_hash(g)
            op["d"] = g.current_node.depth
            op["np"] = g.current_node.next_player
            ops.append(op)
        name = f"synth{gi:03d}.sgf"
        sgf = g.root.sgf()
        with open(os.path.join(CORPUS, "synth", name), "w", encoding="utf-8", newline="") as f:
            f.write(sgf)
        rows.append({"f": "synth/" + name, "init": init, "ops": ops, "final": sgf,
                     "start_ab": g.root.get_list_property("AB", []) if ha else None})
    write_jsonl("synth_play.jsonl", rows)


if __name__ == "__main__":
    main()
