#!/usr/bin/env python3
# SPDX-License-Identifier: MPL-2.0
# This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
# distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
import os
import sys

os.environ["QT_QPA_PLATFORM"] = "offscreen"
from PyQt6.QtCore import Qt
from PyQt6.QtGui import QColor, QGuiApplication, QImage, QPainter

_app = QGuiApplication([])
out, *srcs = sys.argv[1:]
imgs = [QImage(s) for s in srcs]
bad = [s for s, i in zip(srcs, imgs) if i.isNull()]
if bad:
    print("missing:", bad)
    sys.exit(1)
h = int(os.environ.get("BIQ_COMPOSE_H", "0")) or max(i.height() for i in imgs)
scaled = [i if i.height() == h else i.scaledToHeight(h, Qt.TransformationMode.SmoothTransformation) for i in imgs]
gap = 8
w = sum(i.width() for i in scaled) + gap * (len(scaled) - 1)
res = QImage(w, h, QImage.Format.Format_RGB32)
res.fill(QColor("#888888"))
p = QPainter(res)
x = 0
for i in scaled:
    p.drawImage(x, 0, i)
    x += i.width() + gap
p.end()
print("saved", out, res.save(out))
