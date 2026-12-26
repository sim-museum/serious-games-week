#!/usr/bin/env python3
# SPDX-License-Identifier: MPL-2.0
import os, sys, json, csv
import numpy as np

PIECE = 16.0
NOISE = float(os.environ.get('NOISE', '0'))
RNG = np.random.default_rng(1216)


def medf(a, w=5):
    p = np.pad(a, w // 2, mode='edge')
    return np.array([np.median(p[i:i + w]) for i in range(len(a))])


def smooth(a, w):
    k = np.ones(w) / w
    return np.convolve(np.pad(a, w // 2, mode='edge'), k, 'valid')


def load(path):
    raw = {}
    with open(path) as f:
        for r in csv.DictReader(f):
            key = (int(r['seed']), int(r['stretch']), int(r['p']))
            raw.setdefault(key, []).append((float(r['t']), float(r['x']), float(r['z']), int(r['team']), int(r['holder'])))
    tr = {}
    for key, rows in raw.items():
        a = np.array(rows)
        cut = np.nonzero(np.diff(a[:, 0]) > 0.2)[0] + 1
        for j, b in enumerate(np.split(a, cut)):
            n = int(PIECE * 30)
            for k in range(0, len(b), n):
                c = b[k:k + n]
                if len(c) < 15:
                    continue
                t = c[:, 0]
                cx, cz = c[:, 1], c[:, 2]
                if NOISE > 0:
                    cx, cz = cx + RNG.normal(0, NOISE, len(cx)), cz + RNG.normal(0, NOISE, len(cz))
                X, Y = smooth(medf(cx), 9), smooth(medf(cz), 9)
                vx, vy = np.gradient(X, t), np.gradient(Y, t)
                tr[(key, j, k)] = dict(t=t, X=X, Y=Y, sp=np.hypot(vx, vy), team=int(c[0, 3]), holder=c[:, 4] > 0,
                                       k=np.round(t * 30).astype(int), seed=key[0])
    return tr


def analyse(tr):
    S = dict(tracks=[], bursts=[], marks=[])
    for i, o in tr.items():
        t, sp = o['t'], o['sp']
        dur = t[-1] - t[0]
        k = 15
        ps = max(np.convolve(sp, np.ones(k) / k, 'valid')) if len(sp) > k else sp.max()
        S['tracks'].append(dict(dur=float(dur), peak05=float(ps), mean=float(sp.mean()), frac_gt4=float((sp > 4).mean()),
                                frac_lt1=float((sp < 1).mean())))
        hi = sp > 4.0
        j = 0
        while j < len(sp):
            if not hi[j]:
                j += 1
                continue
            a = j
            while j < len(sp) and hi[j]:
                j += 1
            b = j - 1
            if t[b] - t[a] < 0.3:
                continue
            s0 = a
            while s0 > 0 and sp[s0] > 1.5:
                s0 -= 1
            e0 = b
            while e0 < len(sp) - 1 and sp[e0] > 1.5:
                e0 += 1
            pk = int(a + np.argmax(sp[a:b + 1]))
            acc_t = None
            if sp[s0] <= 1.5:
                q = np.nonzero(sp[s0:pk + 1] >= 0.9 * sp[pk])[0]
                if len(q):
                    acc_t = float(t[s0 + q[0]] - t[s0])
            dec = None
            if sp[e0] <= 1.5:
                seg_sp = sp[pk:e0 + 1]
                seg_t = t[pk:e0 + 1]
                if len(seg_sp) > 9:
                    dec = float(max((seg_sp[m] - seg_sp[m + 9]) / (seg_t[m + 9] - seg_t[m]) for m in range(len(seg_sp) - 9)))
            st0 = s0
            while st0 > 0 and sp[st0] > 1.0:
                st0 -= 1
            sp5 = sp10 = g05 = None
            if sp[st0] <= 1.0:
                cum = np.concatenate([[0], np.cumsum(sp[st0:e0] * np.diff(t[st0:e0 + 1]))])
                q = np.nonzero(cum >= 5)[0]
                sp5 = float(t[st0 + q[0]] - t[st0]) if len(q) else None
                q = np.nonzero(cum >= 10)[0]
                sp10 = float(t[st0 + q[0]] - t[st0]) if len(q) else None
                q = np.searchsorted(t, t[st0] + 0.5)
                g05 = float(sp[min(q, len(sp) - 1)] - sp[st0])
            dist = float(np.sum(sp[s0:e0] * np.diff(t[s0:e0 + 1]))) if e0 > s0 else 0.0
            S['bursts'].append(dict(dur_gt4=float(t[b] - t[a]), peak=float(sp[pk]), from_stand=bool(sp[s0] <= 1.5),
                                    to_stand=bool(sp[e0] <= 1.5), acc_t=acc_t, dec=dec, dist=dist, sp5=sp5, sp10=sp10,
                                    g05=g05, whole=float(t[e0] - t[s0])))
    ids = list(tr)
    for ii, i in enumerate(ids):
        for j in ids[ii + 1:]:
            if tr[i]['seed'] != tr[j]['seed'] or tr[i]['team'] == tr[j]['team']:
                continue
            ki, kj = tr[i]['k'], tr[j]['k']
            if ki[-1] < kj[0] or kj[-1] < ki[0]:
                continue
            com = np.intersect1d(ki, kj)
            if len(com) < 30:
                continue
            a = np.searchsorted(ki, com)
            b = np.searchsorted(kj, com)
            d = np.hypot(tr[i]['X'][a] - tr[j]['X'][b], tr[i]['Y'][a] - tr[j]['Y'][b])
            ok = (d < 2.5) & (tr[i]['sp'][a] < 2.0) & (tr[j]['sp'][b] < 2.0)
            m = 0
            while m < len(ok):
                if not ok[m]:
                    m += 1
                    continue
                s = m
                while m < len(ok) and (ok[m] or (m + 3 < len(ok) and ok[m:m + 4].any())):
                    m += 1
                if m - s >= 30:
                    held = bool(tr[i]['holder'][a[s:m]].any() or tr[j]['holder'][b[s:m]].any())
                    S['marks'].append(dict(dur=float((m - s) / 30), d_med=float(np.median(d[s:m])), thrower=held))
    return S


def stat(a):
    a = np.array([x for x in a if x is not None])
    if not len(a):
        return None
    return dict(n=int(len(a)), median=float(np.median(a)), mean=float(a.mean()), p10=float(np.percentile(a, 10)),
                p90=float(np.percentile(a, 90)), max=float(a.max()))


def report(S, label):
    T = [x for x in S['tracks'] if x['dur'] >= 3]
    B = S['bursts']
    M = S['marks']
    R = {
        'mean speed (per piece)': stat([x['mean'] for x in T]),
        'share > 4 m/s': stat([x['frac_gt4'] for x in T]),
        'share < 1 m/s': stat([x['frac_lt1'] for x in T]),
        'best 0.5 s speed': stat([x['peak05'] for x in T]),
        'run peak': stat([x['peak'] for x in B]),
        'run time > 4 m/s': stat([x['dur_gt4'] for x in B]),
        'whole run (s)': stat([x['whole'] for x in B if x['from_stand'] and x['to_stand']]),
        'whole run (m)': stat([x['dist'] for x in B if x['from_stand'] and x['to_stand']]),
        '5 m from standing (s)': stat([x['sp5'] for x in B]),
        '10 m from standing (s)': stat([x['sp10'] for x in B]),
        'gain first 0.5 s': stat([x['g05'] for x in B]),
        'to 90% of peak (s)': stat([x['acc_t'] for x in B]),
        'peak decel (m/s2)': stat([x['dec'] for x in B]),
        'marking dist (pairs)': stat([x['d_med'] for x in M]),
        'marking dist, no thrower': stat([x['d_med'] for x in M if not x['thrower']]),
        'pair lasts (s)': stat([x['dur'] for x in M]),
    }
    print('== %s: %d pieces >= 3 s, %d runs over 4 m/s, %d pairs' % (label, len(T), len(B), len(M)))
    for k, v in R.items():
        if v is None:
            print('%-26s -' % k)
        else:
            print('%-26s n %5d  median %6.2f  mean %6.2f  p10 %6.2f  p90 %6.2f  max %6.2f' % (k, v['n'], v['median'], v['mean'], v['p10'], v['p90'], v['max']))
    return R


if __name__ == '__main__':
    tr = load(sys.argv[1])
    R = report(analyse(tr), sys.argv[2] if len(sys.argv) > 2 else sys.argv[1])
    if len(sys.argv) > 3:
        json.dump(R, open(sys.argv[3], 'w'), indent=1)
