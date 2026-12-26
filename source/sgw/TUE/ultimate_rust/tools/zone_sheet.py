#!/usr/bin/env python3
# SPDX-License-Identifier: MPL-2.0
import sys, csv, collections
import matplotlib; matplotlib.use('Agg'); import matplotlib.pyplot as plt
rows = list(csv.DictReader(open(sys.argv[1])))
t0 = float(sys.argv[3])
by_t = collections.defaultdict(list)
for r in rows: by_t[float(r['t'])].append(r)
ts = sorted(by_t)
def at(t): return min(ts, key=lambda x: abs(x - t))
frames = [at(t0 - 5.4 + 0.6 * i) for i in range(13)]
fig, axs = plt.subplots(4, 4, figsize=(16, 13)); axs = axs.ravel()
hold_prev = None; events = []
for t in ts:
    h = [r['id'] for r in by_t[t] if r['holder'] == 'true']
    if h and h[0] != hold_prev:
        events.append((t, h[0])); hold_prev = h[0]
for ax, t in zip(axs, frames):
    rs = by_t[t]; off = int(rs[0]['offence']); d = int(rs[0]['dir'])
    for r in rs:
        x, z = float(r['x']) * d, float(r['z'])
        past = [rr for tt in ts if t - 0.6 <= tt <= t for rr in by_t[tt] if rr['id'] == r['id']]
        ax.plot([float(p['x']) * d for p in past], [float(p['z']) for p in past], '-', color='grey', lw=0.8)
        if r['id'] == 'disc':
            ax.plot(x, z, 'o', color='black', ms=4); continue
        o = int(r['team']) == off
        mk = 's' if r['zone_role'] == 'cup' and not o else 'o'
        ax.plot(x, z, mk, ms=8, mfc='white' if o else 'maroon', mec='black')
        if r['holder'] == 'true': ax.plot(x, z, 'o', ms=16, mfc='none', mec='gold', mew=2)
        if not o and r['zone_role'] in ('deep', 'middle', 'wing_l', 'wing_r'): ax.text(x + 0.6, z + 0.6, r['zone_role'][:4], fontsize=6, color='maroon')
    ax.set_xlim(-60 * 0 + min(float(r['x']) * d for r in rs) - 6, max(float(r['x']) * d for r in rs) + 6)
    ax.set_ylim(-19, 19); ax.set_aspect('equal'); ax.axhline(18.3, color='k', lw=0.5); ax.axhline(-18.3, color='k', lw=0.5)
    ax.set_title(f't0{t - t0:+.1f} s', fontsize=9); ax.tick_params(labelsize=6)
ax = axs[13]; ax.axis('off')
ax.text(0, 0.9, 'catches (holder changes) near t0:', fontsize=9)
for i, (t, h) in enumerate([e for e in events if t0 - 6 <= e[0] <= t0 + 2][:8]):
    ax.text(0, 0.8 - 0.1 * i, f'{t - t0:+.1f} s: player {h}', fontsize=8)
for a in axs[14:]: a.axis('off')
fig.suptitle('Against the zone: a swing, then the seam pass (the sim, seed ' + sys.argv[4] + '); attack to the right, white the offence, maroon the zone (squares the cup), gold ring the holder', fontsize=11)
fig.tight_layout(); fig.savefig(sys.argv[2], dpi=70)
