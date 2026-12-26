#!/usr/bin/env python3
# SPDX-License-Identifier: MPL-2.0
# This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
# distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
import struct
import sys

import numpy as np

src = sys.argv[1] if len(sys.argv) > 1 else "/home/user/sgw/WED/kramnikChess/kramnikchess/assets/board3d/pieces.npz"
out = sys.argv[2] if len(sys.argv) > 2 else "crates/games/kramnik_ui/assets/pieces.bin"
d = np.load(src)
buf = bytearray(b"KP3D" + struct.pack("<I", 6))
for k in "PNBRQK":
    pos, nrm = d[k + "_pos"], d[k + "_nrm"]
    q = np.hstack([np.round(pos * 16384), np.round(nrm * 127)]).astype(np.int32)
    uniq, inv = np.unique(q, axis=0, return_inverse=True)
    inv = inv.reshape(-1)
    assert len(uniq) < 65536 and np.abs(uniq[:, :3]).max() < 32768
    buf += struct.pack("<II", len(uniq), len(inv))
    for row in uniq:
        buf += struct.pack("<hhhbbb", *[int(v) for v in row])
    buf += inv.astype("<u2").tobytes()
open(out, "wb").write(buf)
print(out, len(buf), "bytes")
