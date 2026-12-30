#!/usr/bin/env python3
# SPDX-License-Identifier: MPL-2.0
# This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
# distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
import sys, struct, zlib
import numpy as np
from scipy.ndimage import distance_transform_edt

NBLK, PX, UNIT_M, CAP_M = 512, 32, 20, 5100
CELL_M = 1310.72 / PX
AT_SEA, AT_STREAM = 20, 21
K_ABSENT, K_UNIFORM, K_CHUNK = 0, 1, 2


def main():
    src, out = sys.argv[1], sys.argv[2]
    z = np.load(src)
    assert int(z['px']) == PX
    at = z['at']
    water = (at == AT_SEA) | (at == AT_STREAM)
    n = NBLK * PX
    capc = int(np.ceil(CAP_M / CELL_M)) + 2
    dist = np.zeros((n, n), np.uint8)
    T = 2048
    for r0 in range(0, n, T):
        for c0 in range(0, n, T):
            a0, a1 = max(0, r0 - capc), min(n, r0 + T + capc)
            b0, b1 = max(0, c0 - capc), min(n, c0 + T + capc)
            w = water[a0:a1, b0:b1]
            if not w.any():
                continue
            pad = np.pad(w, 1, constant_values=True) if (a0 == 0 or b0 == 0 or a1 == n or b1 == n) else w
            d = distance_transform_edt(pad) * CELL_M
            if pad is not w:
                d = d[1:-1, 1:-1]
            q = np.minimum(np.round(d / UNIT_M), 255).astype(np.uint8)
            q[~w] = 0
            q[w & (q == 0)] = 1
            dist[r0:r0 + T, c0:c0 + T] = q[r0 - a0:r0 - a0 + min(T, n - r0), c0 - b0:c0 - b0 + min(T, n - c0)]
        print('rows', r0 + T, '/', n, flush=True)
    idx = []
    data = bytearray()
    counts = [0, 0, 0]
    for zb in range(NBLK):
        r0 = (NBLK - 1 - zb) * PX
        for xb in range(NBLK):
            blk = dist[r0:r0 + PX, xb * PX:(xb + 1) * PX][::-1]
            mn, mx = int(blk.min()), int(blk.max())
            if mx == 0:
                idx.append((0, K_ABSENT << 24)); counts[0] += 1
            elif mn == mx:
                idx.append((0, (K_UNIFORM << 24) | mn)); counts[1] += 1
            else:
                c = zlib.compress(np.ascontiguousarray(blk).tobytes(), 9)
                idx.append((len(data), (K_CHUNK << 24) | len(c))); data += c; counts[2] += 1
    hdr = bytearray(b'BOBSEA1\0') + struct.pack('<8I', 1, NBLK, NBLK, PX, UNIT_M, 64, 64 + 8 * NBLK * NBLK, 0)
    hdr += bytes(64 - len(hdr))
    with open(out, 'wb') as f:
        f.write(hdr)
        f.write(b''.join(struct.pack('<II', o, w) for o, w in idx))
        f.write(data)
    print('wrote', out, 'blocks absent/uniform/chunk', counts, 'bytes', 64 + 8 * NBLK * NBLK + len(data))


if __name__ == '__main__':
    main()
