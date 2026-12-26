#!/usr/bin/env python3
# SPDX-License-Identifier: MPL-2.0
# This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
# distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
import sys, os, struct, time
import numpy as np
from PIL import Image, ImageDraw

N = 0xFF
POLY, ROAD, FOLLOW_TO, FOLLOW_FROM, NEW_COORDS = 0xFF, 0xFE, 0xFD, 0xFC, 0xFB
AT_NAMES = ['darkGrass', 'midGrass', 'lightGrass', 'garden', 'golfCourse', 'field1', 'field2', 'field3', 'field4', 'field5',
            'spread1', 'spread2', 'spread3', 'spread4', 'spread5', 'woods', 'swamp', 'rough', 'roughGrass', 'patchyGrass',
            'sea', 'stream', 'village', 'denseTown', 'sparseTown', 'denseCity', 'sparseCity', 'cityBase', 'sand', 'whiteChalk',
            'airField', 'urbanBuildup']
AT_SEA, AT_STREAM, AT_AIRFIELD = 20, 21, 30
BLOCK_CM = 131072
NBLK = 512


class DecodeError(Exception):
    pass


def decode_block(buf, p, lines=None):
    x = [0] * 256; y = [0] * 256
    unp = [[N, N, N, N] for _ in range(256)]
    lastfrom = [N] * 256; lastto = [N] * 256
    x[1], x[2], y[2], y[3] = 256, 256, 256, 256
    unp[0][0], unp[1][0], unp[2][0], unp[3][0] = 1, 2, 3, 0
    lastfrom[0], lastto[0] = 1, 3
    lastfrom[1], lastto[1] = 2, 0
    lastfrom[2], lastto[2] = 3, 1
    lastfrom[3], lastto[3] = 0, 2
    t0, t1, t2, t3 = buf[p], buf[p + 1], buf[p + 2], buf[p + 3]; p += 4
    if t0 == 0xFF and t1 == 0xFF and t3 == 0xFF:
        return [(t2, [(0, 0), (256, 0), (256, 256), (0, 256)])], p, {'special': 1}
    t4 = buf[p]; p += 1
    asz = 0
    if t0 & 0x80:
        t0 &= 0x7F
        b, s = buf[p], buf[p + 1]; p += 2
        if b == 0xFF and s == 0xFF:
            asz = 3; p += 12
        else:
            asz = 1; p += 4
    M = 4
    lx = 0; upf = 0; unp[0][0] = 1
    for _ in range(t0):
        lx += buf[p]; p += 1 + asz
        x[M], y[M] = lx, 0
        lastfrom[M] = unp[M][0] = 1; lastto[M] = upf
        lastfrom[upf] = unp[upf][0] = M; lastto[1] = M
        upf = M; M += 1
    ly = 0; upf = 1; unp[1][0] = 2
    for _ in range(t1):
        ly += buf[p]; p += 1 + asz
        x[M], y[M] = 256, ly
        lastfrom[M] = unp[M][0] = 2; lastto[M] = upf
        lastfrom[upf] = unp[upf][0] = M; lastto[2] = M
        upf = M; M += 1
    lx = 0; upf = 3; unp[2][0] = 3
    for _ in range(t2):
        lx += buf[p]; p += 1 + asz
        x[M], y[M] = lx, 256
        lastfrom[M] = unp[M][0] = upf; lastto[M] = 2
        lastto[upf] = M; lastfrom[2] = unp[2][0] = M
        upf = M; M += 1
    ly = 0; upf = 0; unp[3][0] = 0
    for _ in range(t3):
        ly += buf[p]; p += 1 + asz
        x[M], y[M] = 0, ly
        lastfrom[M] = unp[M][0] = upf; lastto[M] = 3
        lastto[upf] = M; lastfrom[3] = unp[3][0] = M
        upf = M; M += 1
    hpd = M
    M += t4
    if M > 255:
        raise DecodeError('point count %d' % M)
    M &= 0xFF

    polys = []; nroads = 0; overflow = 0; steps = 0
    cl = 0
    endcode = buf[p]; p += 1

    def newpt(idx, p):
        x[idx] = (x[cl] + buf[p]) & 0xFF; y[idx] = (y[cl] + buf[p + 1]) & 0xFF
        return p + 2 + asz

    def unpair(curr, e):
        nonlocal overflow
        u = unp[curr]
        for i in range(4):
            if u[i] == e:
                j = i + 1
                while j < 4 and u[j] != N:
                    j += 1
                u[i] = u[j - 1]; u[j - 1] = N
                return
        v = unp[e]
        for i in range(4):
            if v[i] == N:
                v[i] = curr; return
        overflow += 1

    for point in range(M):
        while lastto[point] == N or unp[point][0] != N:
            steps += 1
            if steps > 4000:
                raise DecodeError('runaway decode')
            if endcode == POLY:
                typ = buf[p]; p += 1
                pts = [point]
                if point != 0 and x[point] == 0 and y[point] == 0:
                    p = newpt(point, p); hpd += 1
                cl = point
                curr = point; last = N
                endcode = unp[curr][0]
                while endcode < ROAD:
                    if endcode == FOLLOW_TO:
                        endcode = lastto[curr]
                    elif endcode == FOLLOW_FROM:
                        endcode = lastfrom[curr]
                    elif endcode == NEW_COORDS:
                        endcode = hpd; hpd = (hpd + 1) & 0xFF
                        p = newpt(endcode, p)
                    pts.append(endcode); cl = endcode
                    if last != N:
                        lastfrom[curr] = last
                    lastto[curr] = endcode
                    unpair(curr, endcode)
                    last = curr; curr = endcode
                    endcode = buf[p]; p += 1
                    steps += 1
                    if steps > 4000:
                        raise DecodeError('runaway poly')
                pts.append(point)
                lastfrom[curr] = last; lastto[curr] = point; lastfrom[point] = curr
                unpair(curr, point)
                polys.append((typ, [(x[i], y[i]) for i in pts]))
            else:
                rtyp = buf[p]; p += 1
                curr = point; endcode = point
                if endcode != 0 and x[endcode] == 0 and y[endcode] == 0:
                    p = newpt(endcode, p); hpd += 1
                cl = endcode
                lpts = [(x[point], y[point])]
                endcode = unp[curr][0]
                last = N
                while endcode < ROAD:
                    if endcode == FOLLOW_TO:
                        endcode = lastto[curr]
                    elif endcode == FOLLOW_FROM:
                        endcode = lastfrom[curr]
                    elif endcode == NEW_COORDS:
                        endcode = hpd; hpd = (hpd + 1) & 0xFF
                        p = newpt(endcode, p)
                    cl = endcode
                    lpts.append((x[endcode], y[endcode]))
                    if last != N:
                        lastfrom[curr] = last
                    lastto[curr] = endcode
                    last = curr; curr = endcode
                    endcode = buf[p]; p += 1
                    steps += 1
                    if steps > 4000:
                        raise DecodeError('runaway road')
                nroads += 1
                if lines is not None:
                    lines.append((rtyp, lpts))
    cl = 0
    while endcode != POLY:
        rtyp = buf[p]; p += 1
        endcode = buf[p]; p += 1
        if endcode == NEW_COORDS:
            endcode = hpd; hpd = (hpd + 1) & 0xFF
            p = newpt(endcode, p)
        point = endcode; cl = endcode
        lpts = [(x[point], y[point])]
        endcode = buf[p]; p += 1
        curr = point; last = N
        while endcode < ROAD:
            if endcode == FOLLOW_TO:
                endcode = lastto[curr]
            elif endcode == FOLLOW_FROM:
                endcode = lastfrom[curr]
            elif endcode == NEW_COORDS:
                endcode = hpd; hpd = (hpd + 1) & 0xFF
                p = newpt(endcode, p)
            cl = endcode
            lpts.append((x[endcode], y[endcode]))
            if last != N:
                lastfrom[curr] = last
            lastto[curr] = endcode
            last = curr; curr = endcode
            endcode = buf[p]; p += 1
            steps += 1
            if steps > 8000:
                raise DecodeError('runaway extra lines')
        nroads += 1
        if lines is not None:
            lines.append((rtyp, lpts))
    if asz == 3:
        p += 1
    return polys, p, {'roads': nroads, 'overflow': overflow}


class GameMap:
    def __init__(self, gamedir):
        d = os.path.join(gamedir, 'Landscap')
        names = {n.lower(): n for n in os.listdir(d)}
        self.dat = open(os.path.join(d, names['north.dat']), 'rb').read()
        ind = open(os.path.join(d, names['north.ind']), 'rb').read()
        self.ind = [struct.unpack_from('<II', ind, 8 * i) for i in range(len(ind) // 8)]

    def row_group(self, g, zb):
        off, ln = self.ind[((zb & 0x1FF) << 3) + (g & 7)]
        if ln == 0:
            return
        p = off; end = off + ln
        for i in range(64):
            if p >= end:
                return
            polys, p, st = decode_block(self.dat, p)
            yield g * 64 + i, polys, st

    def block(self, xb, zb):
        for x, polys, st in self.row_group(xb >> 6, zb):
            if x == xb:
                return polys
        return None


def raster_block(polys, px, types=None):
    im = Image.new('L', (px, px), 255)
    dr = ImageDraw.Draw(im)
    s = px / 256.0
    for typ, pts in polys:
        if typ >= 128:
            continue
        at = typ & 0x1F
        if types is not None and at not in types:
            continue
        if len(pts) >= 3:
            dr.polygon([(a * s, b * s) for a, b in pts], fill=at)
    return np.asarray(im)


def main():
    gamedir, cmd = sys.argv[1], sys.argv[2]
    gm = GameMap(gamedir)
    if cmd == 'scan':
        t = time.time(); nb = npoly = nsp = nerr = novf = 0
        for zb in range(NBLK):
            for g in range(8):
                try:
                    for xb, polys, st in gm.row_group(g, zb):
                        nb += 1; npoly += len(polys); nsp += st.get('special', 0); novf += st.get('overflow', 0)
                except (DecodeError, IndexError) as e:
                    nerr += 1; print('error row', zb, 'group', g, e)
        print(f'blocks {nb} special {nsp} polys {npoly} errors {nerr} unpaired-overflow {novf} time {time.time()-t:.0f}s')
    elif cmd == 'atmap':
        out = sys.argv[3]; px = int(sys.argv[4]) if len(sys.argv) > 4 else 32
        grid = np.full((NBLK * px, NBLK * px), 255, np.uint8)
        af = []; t = time.time(); nerr = 0
        for zb in range(NBLK):
            r0 = (NBLK - 1 - zb) * px
            for g in range(8):
                try:
                    for xb, polys, st in gm.row_group(g, zb):
                        grid[r0:r0 + px, xb * px:(xb + 1) * px] = raster_block(polys, px)
                        for typ, pts in polys:
                            if typ < 128 and (typ & 0x1F) == AT_AIRFIELD:
                                af.append((xb, zb, pts))
                except (DecodeError, IndexError) as e:
                    nerr += 1
            if zb % 64 == 63:
                print(f'row {zb+1}/512 airfield polys {len(af)} errors {nerr} {time.time()-t:.0f}s', flush=True)
        hdr = np.array([(a, b, len(p)) for a, b, p in af], np.int32).reshape(-1, 3)
        pts = np.array([q for _, _, p in af for q in p], np.int16).reshape(-1, 2)
        np.savez_compressed(out, at=grid, px=px, af_hdr=hdr, af_pts=pts)
        print('wrote', out, 'airfield polygons', len(af), 'decode errors', nerr)
    elif cmd == 'block':
        xb, zb, out = int(sys.argv[3]), int(sys.argv[4]), sys.argv[5]
        polys = gm.block(xb, zb)
        a = raster_block(polys, 256)
        rng = np.random.RandomState(1); pal = rng.randint(40, 255, (256, 3)).astype(np.uint8)
        pal[AT_SEA] = (40, 70, 160); pal[AT_STREAM] = (60, 110, 220); pal[AT_AIRFIELD] = (255, 0, 255); pal[15] = (20, 90, 20)
        pal[255] = (0, 0, 0)
        Image.fromarray(pal[a]).save(out)
        for typ, pts in polys:
            print(typ, AT_NAMES[typ & 0x1F] if typ < 128 else 'route%d' % typ, len(pts))


if __name__ == '__main__':
    main()
