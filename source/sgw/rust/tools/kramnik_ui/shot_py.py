#!/usr/bin/env python3
# SPDX-License-Identifier: MPL-2.0
# This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
# distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
import os
import sys
import tempfile
import time

tmp = tempfile.mkdtemp(prefix="kshot_")
for k in ("HOME", "XDG_CONFIG_HOME", "XDG_DATA_HOME", "XDG_CACHE_HOME"):
    os.environ[k] = tmp
os.environ["QT_QPA_PLATFORM"] = "offscreen"
os.environ["SGW_OFF"] = "1"
os.environ["KRAMNIK_TOUR"] = "0"
SRC = "/home/user/sgw/WED/kramnikChess"
sys.path.insert(0, SRC)
from PyQt6.QtWidgets import QApplication

out = sys.argv[1]
args = sys.argv[2:]
w_, h_ = 1600, 960
if len(args) >= 2 and args[0].isdigit() and args[1].isdigit():
    w_, h_ = int(args[0]), int(args[1])
    args = args[2:]
moves = args
app = QApplication(sys.argv[:1])
app.setApplicationName("kramnikChess")
f = app.font()
f.setPointSizeF(max(f.pointSizeF(), 12.5))
app.setFont(f)
from kramnikchess import app as A, engine as E

win = A.MainWindow()
win.mode.setCurrentIndex(win.mode.findData(os.environ.get("KSHOT_MODE", "human")))
if os.environ.get("KSHOT_OPPONENT"):
    win.who.setCurrentIndex(max(0, win.who.findData(os.environ["KSHOT_OPPONENT"])))
if os.environ.get("KSHOT_RATED") == "1":
    from kramnikchess import rating
    win.profile = rating.Profile("Player", 1500)
    win.rated_box.setChecked(True)
win.new_game()
which = os.environ.get("KSHOT_WINDOW", "")
if which == "postgame" and not moves:
    moves = "e2e4 e7e5 d1d2 g8f6 d2d3 f8c5".split()
for mv in moves:
    ms = [m for m in win.game.legal() if E.sqname(m.frm) + E.sqname(m.to) == mv]
    m = ms[0] if ms else win.game.move_from_san(mv)
    win.do_move(m)
for tok in os.environ.get("KSHOT_CLICK", "").split():
    win.on_square((8 - int(tok[1])) * 8 + ord(tok[0]) - 97)
win.resize(w_, h_)
win.show()
app.processEvents()
win.render()
app.processEvents()


def pump(until, secs):
    end = time.time() + secs
    while time.time() < end and not until():
        app.processEvents()
        time.sleep(0.02)


aids = os.environ.get("KSHOT_AIDS")
if aids is not None:
    want = [k for k in aids.split(",") if k]
    an = win.analysis
    for key, box in an.boxes.items():
        box.setChecked(key in want)
    app.processEvents()
    win.render()
    n = len(win.game.history)
    pump(lambda: (not an.needs_engine()) or (an.lines and (not an.on("threat") or "Looking" not in an.threat.text())
                                              and (not an.on("eval") or len(an.evals) > n)), 90)
    sel = os.environ.get("KSHOT_SELECT")
    if sel:
        kind, num = sel.split(":")
        an._pick((kind, int(num)))
    app.processEvents()
    win.render()
    app.processEvents()
if os.environ.get("KSHOT_DIALOG") == "chooser":
    d = A.OpponentDialog(win.people, win.who.currentData(), win)
    d.show()
    app.processEvents()
    d.grab().save(out)
elif which == "lobby":
    from sgwplay.lobby import Lobby
    from sgwplay.pads import Pads
    from kramnikchess import together as TG
    d = Lobby(TG.RULES, win, pads=Pads(win, watch=False), name="Player")
    m = os.environ.get("KSHOT_LOBBY", "local")
    if m in d.mode_buttons:
        d.mode_buttons[m].setChecked(True)
    d.show()
    app.processEvents()
    d.grab().save(out)
    d.browser.stop()
elif which in ("academy", "puzzles", "practice", "tour"):
    from kramnikchess import academy as AC
    from kramnikchess.lessons import Exercise
    if which == "academy":
        d = AC.AcademyWindow(win)
        if os.environ.get("KSHOT_LESSON"):
            d.list.setCurrentRow(int(os.environ["KSHOT_LESSON"]))
    elif which == "puzzles":
        d = AC.PuzzleWindow(win, seed=1)
    elif which == "tour":
        d = AC.TourWindow(win)
    else:
        ex = Exercise("6k1/8/8/8/8/8/5PPP/4r1K1 w - - 0 1", "White is in check on the back rank. Find a way out.",
                      ["g1g2"], "The king takes its own pawn.")
        d = AC.PracticeDialog([ex, ex], win)
    d.show()
    app.processEvents()
    for tok in os.environ.get("KSHOT_PLAY", "").split():
        view = d.view
        orient = view.board.orient
        for sq in (E.sq_of_name(tok[0:2]) if hasattr(E, "sq_of_name") else (8 - int(tok[1])) * 8 + ord(tok[0]) - 97,
                   E.sq_of_name(tok[2:4]) if hasattr(E, "sq_of_name") else (8 - int(tok[3])) * 8 + ord(tok[2]) - 97):
            view.on_square(sq)
    app.processEvents()
    d.grab().save(out)
elif which == "postgame":
    from kramnikchess import postgame as PG
    win.game.mode, win.game.human = "ai", "w"
    ucis = [E.sqname(h["m"].frm) + E.sqname(h["m"].to) + (h["m"].promo or "") for h in win.game.history]
    sans = [h["san"] for h in win.game.history]
    mine = win._opponent().rating if win._opponent() else 1400
    d = PG.PostGameDialog(win, ucis, sans, 0.0, "Player", "Daniel Park", win.people, "Daniel Park", mine, "")
    d.show()
    pump(lambda: d.moments is not None, 150)
    app.processEvents()
    d.adjustSize()
    app.processEvents()
    d.grab().save(out)
    d.thread.cancelled = True
elif which == "rating":
    from kramnikchess import postgame as PG, rating
    pr = rating.Profile("Player", 1500, path=os.path.join(tmp, "profile.json"))
    for opp, orat, sc, col, plies, t in (("Daniel Park", 1500, 1.0, "w", 40, 1_700_049_600),
                                         ("Grace Liu", 1700, 0.0, "b", 30, 1_700_308_800),
                                         ("Arjun Sandhu", 1300, 1.0, "w", 52, 1_700_568_000)):
        time.time = lambda t=t: t
        pr.record(opp, orat, sc, col, plies, "")
    d = PG.RatingHistoryDialog(win, pr, rating.PROVISIONAL)
    d.show()
    app.processEvents()
    d.grab().save(out)
elif os.environ.get("KSHOT_STYLE") == "3d":
    from PyQt6.QtGui import QOffscreenSurface, QOpenGLContext, QPainter, QSurfaceFormat
    from PyQt6.QtOpenGL import QOpenGLFramebufferObject, QOpenGLFramebufferObjectFormat, QOpenGLVersionFunctionsFactory, QOpenGLVersionProfile
    from kramnikchess import boardgl as BG
    fmt = BG.surface_format()
    QSurfaceFormat.setDefaultFormat(fmt)
    surf = QOffscreenSurface()
    surf.setFormat(fmt)
    surf.create()
    ctx = QOpenGLContext()
    ctx.setFormat(fmt)
    assert ctx.create(), "no GL context"
    assert ctx.makeCurrent(surf), "makeCurrent failed"
    prof = QOpenGLVersionProfile()
    prof.setVersion(4, 1)
    prof.setProfile(QSurfaceFormat.OpenGLContextProfile.CoreProfile)
    gl = QOpenGLVersionFunctionsFactory.get(prof, ctx)
    b = BG.Board3D()
    src = win.board2d
    b.copy_state(src)
    b._shown = list(b.board)
    r2d = win.boardw.geometry()
    W, H = r2d.width(), r2d.height()
    b.resize(W, H)
    fo = QOpenGLFramebufferObjectFormat()
    fo.setSamples(0)
    fo.setAttachment(QOpenGLFramebufferObject.Attachment.CombinedDepthStencil)
    fbo = QOpenGLFramebufferObject(W, H, fo)
    fbo.bind()
    rend = BG.Renderer(gl)
    rend.draw(b, W, H)
    gl.glFinish()
    img = fbo.toImage()
    fbo.release()
    full = win.grab().toImage()
    p = QPainter(full)
    p.drawImage(r2d.topLeft(), img)
    p.end()
    full.save(out)
else:
    win.grab().save(out)
win.tick.stop()
print("saved", out, win.size().width(), win.size().height())
os._exit(0)
