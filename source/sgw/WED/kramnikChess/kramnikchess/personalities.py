# SPDX-License-Identifier: MPL-2.0
# This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
# distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
import glob
import os
import re
import struct
from dataclasses import dataclass, field

HERE = os.path.dirname(os.path.abspath(__file__))
WED = os.path.dirname(os.path.dirname(HERE))

TERMS = ("Centre", "Mobility", "KingSafety", "PassedPawns", "PawnWeakness")
PIECES = ("Queen", "Rook", "Bishop", "Knight", "Pawn")
BASE = {"Queen": 90, "Rook": 50, "Bishop": 30, "Knight": 30, "Pawn": 10}

LADDER = [(16, 1163), (64, 1272), (128, 1493), (181, 1597), (256, 1691), (362, 1766), (1024, 1983), (1448, 2090),
          (2048, 2160), (2896, 2350), (4096, 2497), (5793, 2656), (8192, 2702), (11585, 2872), (16384, 2962),
          (65536, 3300)]
FLOOR = LADDER[0][1]

BLUNDER_LADDER = [(0.0, 1163), (0.05, 992), (0.10, 920), (0.20, 758), (0.35, 499), (0.50, 226), (0.75, -87), (1.0, -327)]

NOISE_LADDER = [(0, 1163), (100, 1146), (200, 1106), (400, 1042), (775, 936), (1500, 753), (3000, 451), (6000, 232)]
NOISE_TOP_UP = [(0.0, 232), (0.15, 69), (0.35, -76), (0.6, -211), (1.0, -401)]


def _down(ladder, rating):
    for (k0, r0), (k1, r1) in zip(ladder, ladder[1:]):
        if rating >= r1:
            return k0 + (k1 - k0) * (r0 - rating) / max(1, r0 - r1)
    return ladder[-1][0]


def noise_for(rating):
    if rating >= FLOOR:
        return 0, 0.0
    if rating >= NOISE_LADDER[-1][1]:
        return round(_down(NOISE_LADDER, rating)), 0.0
    return NOISE_LADDER[-1][0], round(_down(NOISE_TOP_UP, rating), 3)


def blunder_for(rating):
    if rating >= FLOOR:
        return 0.0
    for (p0, r0), (p1, r1) in zip(BLUNDER_LADDER, BLUNDER_LADDER[1:]):
        if rating >= r1:
            return p0 + (p1 - p0) * (r0 - rating) / max(1, r0 - r1)
    return BLUNDER_LADDER[-1][0]


def style_features(p):
    pos_w, mat_w = p.weights()
    pos = sum(abs(a - 100) + abs(b - 100) for a, b in pos_w.values()) / 100
    mat = sum(abs(a - 100) + abs(b - 100) for a, b in mat_w.values()) / 100
    return abs(p.attack) / 100, abs(p.trade) / 100, pos, mat, min(100, p.randomness) / 100

STYLE_COST = (0.0, 46.4, 21.9, 0.0, 11.0)
KANSAS_COST = 1.3


def style_cost(p):
    return sum(c * x for c, x in zip(STYLE_COST, style_features(p))) + KANSAS_COST * getattr(p, "kansas", 0)


def level_for(rating):
    if rating <= FLOOR:
        return LADDER[0][0], noise_for(rating)[0]
    for (n0, r0), (n1, r1) in zip(LADDER, LADDER[1:]):
        if rating <= r1:
            t = (rating - r0) / max(1, r1 - r0)
            return round(n0 * (n1 / n0) ** t), 0.0
    return LADDER[-1][0], 0.0


def engine_elo(rating):
    return rating


@dataclass
class Personality:
    name: str
    rating: int
    style: str = ""
    bio: str = ""
    strength: int = 100
    randomness: int = 0
    max_depth: int = 99
    contempt: int = 0
    attack: int = 0
    trade: int = 0
    balance: int = 0
    trade_down: bool = False
    positional: dict = field(default_factory=lambda: {t: (100, 100) for t in TERMS})
    material: dict = field(default_factory=lambda: {p: (BASE[p], BASE[p]) for p in PIECES})
    book: str = ""
    source: str = "Kramnik chess"
    engine: str = "fsf"
    net: str = ""
    nodes: int = 0
    net_name: str = ""
    blunder: float = -1.0
    noise: int = -1
    compensate: bool = True
    kansas: int = 0
    motif: str = ""
    adjust: int = 0
    reach: int = 0

    def weights(self):
        b = (max(-100, min(100, self.balance)) + 100) / 2 + 25
        clip = lambda x: max(0, min(400, round(x)))
        pos = {t: tuple(clip(v * 75 / (150 - b)) for v in self.positional[t]) for t in TERMS}
        mat = {p: tuple(clip(v * 100 / BASE[p] * 75 / b) for v in self.material[p]) for p in PIECES}
        return pos, mat

    def engine_options(self):
        o = {}
        pos, mat = self.weights()
        for t in TERMS:
            o["CM %s Own" % t], o["CM %s Opp" % t] = pos[t]
        for p in PIECES:
            o["CM %s Own" % p], o["CM %s Opp" % p] = mat[p]
        o["CM Contempt"] = max(-1000, min(1000, self.contempt))
        o["CM Attack"] = max(-100, min(100, self.attack))
        o["CM Trade"] = max(-100, min(100, self.trade))
        o["CM Trade Down"] = "true" if self.trade_down else "false"
        o["CM Randomness"] = self.total_randomness()
        o["CM Noise"] = self.search_noise()
        o["UCI_LimitStrength"] = "false"
        return o

    def effective_rating(self):
        return self.rating + (style_cost(self) if self.compensate else 0) + self.adjust

    def search_nodes(self):
        return level_for(self.effective_rating())[0] if self.rating < 2850 else 0

    def total_randomness(self):
        return min(100, self.randomness)

    def search_noise(self):
        return self.noise if self.noise >= 0 else noise_for(self.effective_rating())[0]

    def blunder_rate(self):
        return self.blunder if self.blunder >= 0 else noise_for(self.effective_rating())[1]


def chessmaster_dir():
    env = os.environ.get("KRAMNIK_CHESSMASTER")
    cands = [env] if env else []
    for pf in ("Program Files (x86)", "Program Files"):
        cands.append(os.path.join(WED, "chessmaster", "WP", "drive_c", pf, "Ubisoft", "Chessmaster Grandmaster Edition"))
    for c in cands:
        if c and os.path.isdir(os.path.join(c, "Data", "Personalities")):
            return c
    return None


def _cstr(b):
    return b.split(b"\0")[0].decode("latin-1")


def read_cmp(path):
    with open(path, "rb") as f:
        b = f.read()
    if len(b) < 0x1E4 or not b.startswith(b"Chessmaster"):
        raise ValueError("not a Chessmaster personality: " + path)
    v = struct.unpack_from("<38i", b, 0x20)
    style = _cstr(b[0x1E2:0x1E2 + 0x40])
    texts = [t.decode("latin-1") for t in re.findall(rb"[\x20-\x7e\x80-\xff]{40,}", b[0x1E2 + len(style) + 1:])]
    bio = max(texts, key=len) if texts else ""
    pos = {t: (v[16 + 2 * i], v[17 + 2 * i]) for i, t in enumerate(TERMS)}
    mat = {p: (v[26 + 2 * i], v[27 + 2 * i]) for i, p in enumerate(PIECES)}
    return Personality(name=os.path.splitext(os.path.basename(path))[0], rating=v[6], style=style.strip(), bio=bio,
                       strength=v[9], randomness=v[10], max_depth=v[12], contempt=v[14], trade=v[8], balance=v[15],
                       trade_down=True, positional=pos, material=mat, book=_cstr(b[0xC0:0xE0]), source="Chessmaster")


def load_chessmaster(directory=None):
    d = directory or chessmaster_dir()
    if not d:
        return []
    out = []
    for f in sorted(glob.glob(os.path.join(d, "Data", "Personalities", "*.CMP"))):
        try:
            out.append(read_cmp(f))
        except (OSError, ValueError, struct.error):
            continue
    return out


def _p(name, rating, style, **kw):
    return Personality(name=name, rating=rating, style=style, **kw)

ROSTER = [
    _p("Ethan Wong", 800, "a beginner who grabs whatever is offered", randomness=30,
       material={**{p: (BASE[p], BASE[p]) for p in PIECES}, "Pawn": (10, 14)}),
    _p("Morgan", 1150, "steady and careful; trades when in doubt", randomness=15, attack=-30,
       positional={**{t: (100, 100) for t in TERMS}, "KingSafety": (140, 90)}),
    _p("Ines", 1400, "loves the bishop pair and open lines", randomness=10,
       material={**{p: (BASE[p], BASE[p]) for p in PIECES}, "Bishop": (36, 30)},
       positional={**{t: (100, 100) for t in TERMS}, "Mobility": (130, 100)}),
    _p("Tomas", 1650, "a pawn snatcher who defends what he took", randomness=8, attack=-20,
       material={**{p: (BASE[p], BASE[p]) for p in PIECES}, "Pawn": (11, 13)}),
    _p("Yara", 1900, "an attacker who goes for the king", randomness=6, attack=40, contempt=50,
       positional={**{t: (100, 100) for t in TERMS}, "KingSafety": (90, 140)}),
    _p("Lev", 2150, "positional; squeezes with space and structure", randomness=4, contempt=20,
       positional={**{t: (100, 100) for t in TERMS}, "Centre": (140, 110), "PawnWeakness": (120, 130)}),
    _p("Odile", 2400, "a passed-pawn endgame specialist", randomness=2,
       positional={**{t: (100, 100) for t in TERMS}, "PassedPawns": (150, 130)}),
    _p("Lucas Novak", 2850, "full strength, no style, no mercy"),
]

def _s(name, rating, style, motif, kansas, bio, **kw):
    return Personality(name=name, rating=rating, style=style, motif=motif, kansas=kansas, bio=bio, **kw)


SPECIALISTS = [
    _s("Arjun Sandhu", 950, "a beginner whose king slips out of trouble through its own pieces", "escape", 60,
       "Arjun plays like any beginner, except for one habit: when his king is in danger it takes one of its own pieces "
       "to get out. Mates that would work in ordinary chess often fail against him.\n"
       "Watch for: a king that captures its own pawn or piece to escape a check.", randomness=20, adjust=-95),
    _s("Priya Gill", 1250, "opens files by taking her own pawns", "attack", 70,
       "Priya pushes a rook's pawn, then takes it with her own rook and swings the rook into the attack. In ordinary "
       "chess a closed file stays closed; against Priya it opens in one move.\n"
       "Watch for: Rxh-pawn or Qxh-pawn opening a file toward your king.", randomness=10, attack=40,
       positional={**{t: (100, 100) for t in TERMS}, "KingSafety": (100, 130)}, adjust=21),
    _s("Daniel Park", 1500, "frees a buried piece by taking his own pawn", "activation", 70,
       "Daniel hates a bad piece. A bishop blocked by its own pawns, or a rook with no open file, takes a pawn of its "
       "own and is in play a move later. His positions look passive until they suddenly aren't.\n"
       "Watch for: a bishop or rook capturing its own pawn to reach a long diagonal or an open file.", randomness=8,
       positional={**{t: (100, 100) for t in TERMS}, "Mobility": (140, 100)}, adjust=0),
    _s("Grace Liu", 1750, "a defender whose king walks through its own army", "escape,king-other,king-walk", 80,
       "Grace lets you attack. When the mate seems certain, her king takes its own rook or pawn and walks away, and "
       "your pieces are left on the wrong side of the board. Even in quiet positions her king takes its own pawns to "
       "step where it wants.\n"
       "Watch for: before you go for mate, check every square next to her king, including the ones her own men "
       "stand on.", randomness=6, attack=-30,
       positional={**{t: (100, 100) for t in TERMS}, "KingSafety": (130, 100)}, reach=120, adjust=14),
    _s("Owen MacLeod", 2000, "a tactician: self-captures with check, and material won straight back", "check", 80,
       "Owen's self-captures are never gifts. He takes his own piece to give check, uncover an attack or open a "
       "line, and wins the material back a move or two later.\n"
       "Watch for: discovered checks made by a pawn or piece taking one of its own.", randomness=4, attack=30, adjust=-138),
    _s("Simran Dhillon", 2250, "an endgame technician: her pieces reroute through their own men, her pawns promote through them",
       "promotion,king-walk,reposition", 80,
       "Simran's pieces take their own men to reach the squares they want: a bishop takes its own pawn to reach a "
       "diagonal, a knight its own pawn to reach an outpost. In the endgame her pawn on the seventh promotes by taking "
       "her own piece in front of it, and her king breaks into fortresses by taking its own blocking pawns.\n"
       "Watch for: a piece that could take one of her own men to land on a better square, and a piece placed in front "
       "of her own passed pawn.", randomness=2,
       positional={**{t: (100, 100) for t in TERMS}, "PassedPawns": (150, 130)}, reach=60, adjust=-102),
    _s("Kevin Zhang", 2500, "plays ordinary-looking chess in which the threat of self-capture decides", "", 100,
       "Kevin seldom self-captures. He plays for positions where your natural move, the best one in ordinary chess, "
       "loses because of a self-capture you did not consider, by him or by you.\n"
       "Watch for: every move, ask what each side could take of its own.", randomness=2, contempt=20, adjust=-41),
    _s("Vivian Chen", 2600, "the strongest specialist: every motif, every threat", "", 100,
       "Vivian uses all of Kramnik chess: file openers, escapes, promotions through her own pieces and the quiet "
       "threats that decide most games between strong players.\n"
       "Watch for: everything.", randomness=1, contempt=30, adjust=-62),
]

LEELA_LEVELS = [(1910, 0.3), (1650, 0.5), (1370, 0.6), (1150, 0.7)]
MAIA_MEASURED = [(1100, 1219), (1300, 1385), (1500, 1483), (1700, 1477), (1900, 1484)]
BEST_NET = "kramnik-sp1.pb.gz"
T40_NET = "kramnik-t40a1.pb.gz"


def maia_rating(band):
    pts = MAIA_MEASURED
    if band <= pts[0][0]:
        return pts[0][1]
    for (b0, r0), (b1, r1) in zip(pts, pts[1:]):
        if band <= b1:
            return round(r0 + (r1 - r0) * (band - b0) / (b1 - b0))
    return pts[-1][1]


def leela_roster():
    out = []
    nets = os.path.join(HERE and os.path.dirname(HERE), "engine", "nets")
    best = os.path.join(nets, BEST_NET)
    kr = [best] if os.path.exists(best) else sorted(glob.glob(os.path.join(nets, "kramnik-*.pb.gz")))[-1:]
    t40 = os.path.join(nets, T40_NET)
    from . import lc0_backend
    if os.path.exists(t40) and lc0_backend.choose()[2]:
        out.append(Personality(
            "Leela T40", 2850, "the strongest Kramnik player here: a large network, on the GPU", engine="leela",
            net=t40, nodes=3000,
            bio="A 20-block network adapted to Kramnik chess by self-play on this project. At a second or so a move "
                "it is at least level with full-strength Fairy-Stockfish (EPIC NN, NN-23: 15/30 at 3 s a move; as "
                "played here, 3000 nodes, 14/20 against Lucas at 1 s a move). Where "
                "Fairy-Stockfish calculates, Leela judges: it plays positions, and it knows which self-captures are "
                "worth it. Needs a graphics card: engine/build_lc0_gpu.sh for NVIDIA, engine/build_lc0_opencl.sh for "
                "AMD."))
    if kr:
        out.append(Personality("Leela (Kramnik network)", 2850, "a neural network trained on Kramnik chess", engine="leela",
                               net=kr[0], nodes=800))
        for rating, t in LEELA_LEVELS:
            out.append(Personality("Leela %d" % rating, rating, "the Kramnik network's first instinct, one node, "
                                   "temperature %.1f (measured %d)" % (t, rating), engine="leela", net=kr[0], nodes=1,
                                   randomness=round(100 * t)))
    maia = os.path.join(WED, "INSTALL", "maia_weights")
    for f in sorted(glob.glob(os.path.join(maia, "maia-*.pb.gz"))):
        band = int(re.findall(r"maia-(\d+)", f)[0])
        out.append(Personality("Maia %d" % band, maia_rating(band), "human-like play learned from games of players rated "
                               "about %d; measured %d in Kramnik chess (one node)" % (band, maia_rating(band)),
                               engine="leela", net=f, nodes=1))
    return out

CONTESTANTS = ("Ethan Wong", "Arjun Sandhu", "Priya Gill", "Daniel Park", "Grace Liu", "Owen MacLeod",
               "Simran Dhillon", "Kevin Zhang", "Vivian Chen", "Lucas Novak")

NEURAL_NAMES = {"Maia 1100": "Tiffany Ho", "Maia 1300": "Rohit Bains", "Maia 1900": "Jenny Yang",
                "Leela 1150": "Alex Morrison", "Leela 1370": "Cindy Lam", "Leela 1650": "Navdeep Toor",
                "Leela 1910": "Brian Choi", "Leela (Kramnik network)": "Sarah Thompson", "Leela T40": "Kenji Sato"}


def neural_players():
    from dataclasses import replace
    out = []
    for p in leela_roster():
        if p.name not in NEURAL_NAMES:
            continue
        first = NEURAL_NAMES[p.name].split()[0]
        if p.name.startswith("Maia"):
            band = int(re.findall(r"\d+", p.name)[0])
            style = "plays by intuition, like a human player"
            bio = ("%s plays the move that looks natural, as human players rated about %d do, without calculating "
                   "like the other contestants. The mistakes are human ones, and there are no computer tricks."
                   % (first, band))
        elif p.nodes > 1:
            style = "plays by judgement, with a short look ahead"
            bio = ("%s judges a position by feel and checks the choice with a short look ahead. Strong in quiet "
                   "positions, and knows which self-captures are worth it." % first)
            if p.name == "Leela T40":
                bio += (" At least as strong as Lucas Novak, the full-strength calculator: where Lucas calculates, "
                        "%s judges." % first)
        else:
            style = "plays by intuition, the first move that looks right"
            bio = ("%s plays the move that looks right at first sight, without calculating, and now and then a "
                   "second choice. A good feel for the position; tactics can slip past." % first)
        out.append(replace(p, name=NEURAL_NAMES[p.name], style=style, bio=bio, net_name=p.name))
    return out


def roster():
    own = {p.name: p for p in ROSTER + SPECIALISTS}
    return sorted([own[n] for n in CONTESTANTS] + neural_players(), key=lambda p: p.rating)

EXTRA_NAMES = {"Morgan": "Jason Lee", "Ines": "Anika Patel", "Tomas": "Ryan Huang", "Yara": "Emma Fraser",
               "Lev": "Michelle Kim", "Odile": "Rohan Sidhu"}
NAMES = {
    "ea": (("Emily", "Eric", "Annie", "Brandon", "Cindy", "Justin", "Jessica", "Alvin", "Karen", "Tony", "Joyce",
            "Victor", "Iris", "Henry", "Amy", "Kenny", "Sophia", "Andrew", "Wendy", "Raymond"),
           ("Wang", "Li", "Lam", "Chan", "Ho", "Yang", "Choi", "Cheung", "Nakamura", "Lin", "Xu", "Zhao", "Ma", "Yip",
            "Kwan", "Tse", "Leung", "Sato", "Jung", "Fong")),
    "sa": (("Harpreet", "Gurpreet", "Manpreet", "Jasleen", "Navdeep", "Karan", "Ravi", "Meera", "Dev", "Tanvir",
            "Sana", "Nikhil", "Isha", "Amrit", "Kiran", "Neha"),
           ("Sidhu", "Grewal", "Brar", "Sharma", "Bains", "Mann", "Johal", "Khan", "Gupta", "Reddy", "Iyer",
            "Malhotra", "Chopra", "Bhatia", "Toor", "Atwal")),
    "w": (("Liam", "Olivia", "Noah", "Claire", "Ben", "Sophie", "Jack", "Nathan", "Hannah", "Sam", "Megan", "Tyler"),
          ("Thompson", "Campbell", "Wilson", "Anderson", "Murphy", "Kowalski", "Dubois", "Bergstrom", "Ross",
           "Stewart", "Martin", "Fischer")),
}
MIX = ("ea", "sa", "ea", "w", "ea", "sa", "ea", "ea", "sa", "w")


def contest_names(n, taken=(), seed=1123):
    import random
    rnd, used, out = random.Random(seed), set(taken), []
    while len(out) < n:
        firsts, lasts = NAMES[MIX[len(out) % len(MIX)]]
        name = "%s %s" % (rnd.choice(firsts), rnd.choice(lasts))
        if not any(part in u.split() for u in used for part in name.split()):
            used.add(name)
            out.append(name)
    return out


def tournament_pool():
    from dataclasses import replace
    pool = roster()
    pool += [replace(p, name=EXTRA_NAMES[p.name]) for p in ROSTER if p.name in EXTRA_NAMES]
    ratings = list(range(800, 2701, 100))
    names = contest_names(len(ratings), taken=[p.name for p in pool])
    pool += [Personality(name=n, rating=r, style="steady all-round play") for n, r in zip(names, ratings)]
    return sorted(pool, key=lambda p: p.rating)


def by_name():
    out = {p.name: p for p in ROSTER + SPECIALISTS + tournament_pool()}
    out.update({p.name: p for p in load_chessmaster()})
    out.update({p.name: p for p in leela_roster()})
    return out
