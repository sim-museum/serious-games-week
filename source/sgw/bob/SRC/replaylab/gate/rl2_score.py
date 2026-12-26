# SPDX-License-Identifier: MPL-2.0
# This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
# distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
import sys

import numpy as np
from PyQt6.QtGui import QImage


def load(path):
    im = QImage(path).convertToFormat(QImage.Format.Format_RGB888)
    w, h = im.width(), im.height()
    buf = im.constBits().asstring(im.bytesPerLine() * h)
    a = np.frombuffer(buf, np.uint8).reshape(h, im.bytesPerLine())[:, :w * 3].reshape(h, w, 3)
    return a.astype(np.int16)


a, b = load(sys.argv[1]), load(sys.argv[2])
if a.shape != b.shape:
    print("SIZE MISMATCH", a.shape, b.shape)
    sys.exit(1)
d = np.abs(a - b)
m = d.max(axis=2)
print("mae %.3f  diff>32 %.3f%%  diff>96 %.3f%%  (%dx%d)" % (d.mean(), 100.0 * (m > 32).mean(), 100.0 * (m > 96).mean(),
                                                           a.shape[1], a.shape[0]))
if len(sys.argv) > 3:
    out = np.clip(d * 4, 0, 255).astype(np.uint8)
    im = QImage(out.data, a.shape[1], a.shape[0], a.shape[1] * 3, QImage.Format.Format_RGB888)
    im.save(sys.argv[3])
