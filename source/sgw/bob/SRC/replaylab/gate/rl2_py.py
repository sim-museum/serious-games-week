# SPDX-License-Identifier: MPL-2.0
# This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
# distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
import sys

sys.path.insert(0, "/home/user/replaylab")
from PyQt6.QtCore import QTimer

from replaylab import scene3d, viewer

out = sys.argv[1]
args = sys.argv[2:]
if "--no-overlay" in args:
    args.remove("--no-overlay")
    scene3d.SceneView._overlay = lambda self, qp: None


def snap(w, app, path, at):
    if at is not None:
        w._set_clock(at)
    app.processEvents()
    w.update_cursor()

    def take():
        v = w.view3d
        im = v.grabFramebuffer()
        im.save(out)
        o = v.opts
        print("VIEW %dx%d" % (im.width(), im.height()))
        print("CAMERA centre %.3f %.3f %.3f dist %.3f el %.4f az %.4f origin %.3f %.3f floor %.1f zx %.3f clock %.3f" % (
            o["center"].x(), o["center"].y(), o["center"].z(), o["distance"], o["elevation"], o["azimuth"],
            w.origin[0], w.origin[1], w.origin[2], w.zx, w.clock), flush=True)
        app.quit()
    QTimer.singleShot(800, take)


viewer.snapshot = snap
viewer.main(args + ["--snapshot", "x.png"])
