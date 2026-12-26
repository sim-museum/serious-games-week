#!/usr/bin/env python3
# SPDX-License-Identifier: MPL-2.0
import os, sys, csv, collections
import numpy as np
import matplotlib
matplotlib.use('Agg')
import matplotlib.pyplot as plt
from matplotlib.collections import LineCollection

PL, PW, GOAL = 50.0, 18.5, 32.0


def load(path):
    D = collections.defaultdict(list)
    for r in csv.DictReader(open(path)):
        D[(int(r['seed']), int(r['stretch']))].append(r)
    return D


def short(role):
    return {'stack': 'wait', 'cut': 'CUT', 'clear': 'clear', 'receive': 'catch', 'hold': 'THROW', 'dump': 'dump'}.get(role, role)


ROLE_COL = {'wait': '0.8', 'CUT': 'tab:red', 'clear': 'tab:orange', 'catch': 'tab:green', 'THROW': 'k', 'dump': 'tab:purple'}


def timeline(ax, by, off, t0, t1):
    ps = [p for p, v in sorted(by.items()) if v[0][4] == off]
    for row, p in enumerate(ps):
        v = by[p]
        a = np.array([(x[0], x[1], x[2]) for x in v])
        sp = np.hypot(np.gradient(a[:, 1], a[:, 0]), np.gradient(a[:, 2], a[:, 0])) if len(a) > 2 else np.zeros(len(a))
        for i in range(len(v) - 1):
            r = 'THROW' if v[i][5] else short(v[i][3])
            h = 0.15 + 0.7 * min(sp[i], 7.0) / 7.0
            ax.fill_between([v[i][0], v[i + 1][0]], row - h / 2, row + h / 2, color=ROLE_COL.get(r, 'tab:blue'), lw=0)
    ax.set_yticks(range(len(ps)))
    ax.set_yticklabels([str(p) for p in ps], fontsize=7)
    ax.set_xlim(t0, t1)
    ax.set_ylim(-0.6, len(ps) - 0.4)
    ax.axhline(-0.5, color='0.9')
    ax.tick_params(labelsize=7)
    ax.set_xlabel('s (bars: grey wait in the stack, red cut, orange clear out, green the disc coming to her, black '
                  'holding it; bar height = her speed, full = 7 m/s)', fontsize=7)


def panel(ax, rows, t0, t1, title, tax=None):
    for X in (-PL, -GOAL, GOAL, PL):
        ax.plot([X, X], [-PW, PW], color='0.75', lw=0.8)
    for Y in (-PW, PW):
        ax.plot([-PL, PL], [Y, Y], color='0.75', lw=0.8)
    by = collections.defaultdict(list)
    for r in rows:
        t = float(r['t'])
        if t0 <= t <= t1:
            by[int(r['p'])].append((t, float(r['x']), float(r['z']), r['role'], int(r['team']), int(r['holder'])))
    if not by:
        return
    hold = collections.Counter(v[4] for vs in by.values() for v in vs if v[5])
    off = hold.most_common(1)[0][0] if hold else 0
    xs = []
    for p, v in sorted(by.items()):
        a = np.array([(x[0], x[1], x[2]) for x in v])
        if len(a) < 3:
            continue
        sp = np.hypot(np.gradient(a[:, 1], a[:, 0]), np.gradient(a[:, 2], a[:, 0]))
        pts = a[:, 1:3]
        segs = np.stack([pts[:-1], pts[1:]], axis=1)
        col = np.where(sp[:-1] > 4, 'tab:red', np.where(sp[:-1] > 2, 'tab:blue', '0.55'))
        o = v[0][4] == off
        lc = LineCollection(segs, colors=list(col), linewidths=2.2 if o else 1.2, linestyles='solid' if o else (0, (1, 1.5)))
        ax.add_collection(lc)
        xs.extend(pts[:, 0])
        if o:
            roles = []
            for x in v:
                s = short(x[3])
                if not roles or roles[-1] != s:
                    roles.append(s)
            ax.plot(pts[0, 0], pts[0, 1], 'o', ms=4, color='k')
            k = np.searchsorted(a[:, 0], np.arange(np.ceil(t0), t1, 1.0))
            k = k[k < len(pts)]
            ax.plot(pts[k, 0], pts[k, 1], '.', ms=3, color='k')
            ax.text(pts[-1, 0] + 0.4, pts[-1, 1] + 0.4, '%d %s' % (p, '>'.join(roles[:5])), fontsize=7)
            hp = np.array([(x[1], x[2]) for x in v if x[5]])
            if len(hp):
                ax.plot(hp[:, 0], hp[:, 1], 's', ms=3, color='k')
        else:
            ax.plot(pts[0, 0], pts[0, 1], 'x', ms=4, color='0.3')
    lo, hi = min(xs) - 4, max(xs) + 4
    ax.set_xlim(max(-PL - 1, lo), min(PL + 1, max(hi, lo + 30)))
    ax.set_ylim(-PW - 1, PW + 1)
    ax.set_aspect('equal')
    ax.set_title(title, fontsize=9)
    ax.tick_params(labelsize=7)
    if tax is not None:
        timeline(tax, by, off, t0, t1)


def main():
    D = load(sys.argv[1])
    out = sys.argv[2]
    wins = []
    if len(sys.argv) > 3:
        for w in sys.argv[3:]:
            s, st, t0, t1 = w.split(':')
            wins.append((int(s), int(st), float(t0), float(t1)))
    else:
        for (s, st), rows in sorted(D.items()):
            ts = [float(r['t']) for r in rows]
            if max(ts) - min(ts) >= 8:
                wins.append((s, st, min(ts), min(ts) + 12))
            if len(wins) == 4:
                break
    fig, axs = plt.subplots(2 * len(wins), 1, figsize=(13, 6.6 * len(wins)), squeeze=False,
                            gridspec_kw={'height_ratios': [3.2, 1] * len(wins)})
    for i, (s, st, t0, t1) in enumerate(wins):
        ax, tax = axs[2 * i, 0], axs[2 * i + 1, 0]
        panel(ax, D[(s, st)], t0, t1, '%s  seed %d, stretch %d, %.1f-%.1f s  (solid: attack, dotted: defence; grey < 2 m/s, '
              'blue 2-4, red > 4; o / x start, dots every second, black squares: the disc held)' % (os.environ.get('TOPVIEW_LABEL', ''), s, st, t0, t1), tax)
    fig.tight_layout()
    fig.savefig(out, dpi=90)


if __name__ == '__main__':
    main()
