# SPDX-License-Identifier: MPL-2.0
# This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
# distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
import glob, hashlib, json, os, struct, sys
os.environ["QT_QPA_PLATFORM"] = "offscreen"
import tempfile
os.environ["XDG_CONFIG_HOME"] = tempfile.mkdtemp(prefix="gg_cfg_")
sys.path.insert(0, os.environ.get("JR_NATIVE_DIR", "/home/user/sgw/SAT/jrpkg/juliaRacer/demo/native"))
from PyQt6.QtCore import QPointF, QRectF, Qt
from PyQt6.QtGui import QColor, QFont, QPainter, QPainterPath, QPen
from PyQt6.QtWidgets import QApplication

app = QApplication([])
import analyser as an
import racegraphs as rg
import engine_graphs as eg

R = lambda x: round(float(x), 4)
OPS = []


def col(c):
    if isinstance(c, Qt.GlobalColor):
        c = QColor(c)
    c = QColor(c)
    return "#%02x%02x%02x" % (c.red(), c.green(), c.blue()) + ("" if c.alpha() == 255 else "/%d" % c.alpha())


class FM:
    def __init__(self, px): self.px = px
    def horizontalAdvance(self, s): return 0.5 * self.px * len(s)
    def elidedText(self, s, _mode, w):
        if self.horizontalAdvance(s) <= w: return s
        n = max(0, int(w / (0.5 * self.px)) - 1)
        return s[:n] + "…"


class Rec:
    RenderHint = QPainter.RenderHint

    def __init__(self, dev):
        self.p = QPainter(dev); self.pen = ("#000000", 1.0, False); self.brush = None; self.f = QFont(); self.stack = []

    def fontMetrics(self): return FM(self.f.pointSizeF() * 96 / 72)
    def font(self): return self.f
    def setRenderHint(self, *a): self.p.setRenderHint(*a)
    def setFont(self, f): self.f = QFont(f); self.p.setFont(f)
    def setPen(self, pen):
        self.p.setPen(pen)
        if isinstance(pen, QPen):
            self.pen = ("none" if pen.style() == Qt.PenStyle.NoPen else col(pen.color()), R(pen.widthF()), pen.capStyle() == Qt.PenCapStyle.RoundCap)
        elif isinstance(pen, Qt.PenStyle):
            self.pen = ("none", 0.0, False)
        else:
            self.pen = (col(pen), 1.0, False)
    def setBrush(self, b):
        self.p.setBrush(b)
        self.brush = None if isinstance(b, Qt.BrushStyle) else (col(b.color()) if hasattr(b, "color") else col(b))
    def save(self): self.stack.append((self.pen, self.brush, self.f)); self.p.save(); OPS.append({"op": "save"})
    def restore(self):
        self.pen, self.brush, self.f = self.stack.pop(); self.p.restore(); OPS.append({"op": "restore"})
    def translate(self, x, y): self.p.translate(x, y); OPS.append({"op": "translate", "x": R(x), "y": R(y)})
    def rotate(self, a): self.p.rotate(a); OPS.append({"op": "rotate", "a": R(a)})
    def setClipRect(self, r): self.p.setClipRect(r); OPS.append({"op": "clip", "r": [R(r.x()), R(r.y()), R(r.width()), R(r.height())]})
    def fillRect(self, r, c):
        self.p.fillRect(r, c)
        r = QRectF(r)
        OPS.append({"op": "fill", "r": [R(r.x()), R(r.y()), R(r.width()), R(r.height())], "col": col(c)})
    def drawRect(self, r):
        self.p.drawRect(r); r = QRectF(r)
        OPS.append({"op": "rect", "r": [R(r.x()), R(r.y()), R(r.width()), R(r.height())], "pen": self.pen, "brush": self.brush})
    def drawLine(self, a, b):
        self.p.drawLine(a, b)
        OPS.append({"op": "line", "a": [R(a.x()), R(a.y())], "b": [R(b.x()), R(b.y())], "pen": self.pen})
    def drawPoint(self, a):
        self.p.drawPoint(a); OPS.append({"op": "point", "a": [R(a.x()), R(a.y())], "pen": self.pen})
    def drawPath(self, path):
        self.p.drawPath(path)
        pts = [[R(path.elementAt(i).x), R(path.elementAt(i).y)] for i in range(path.elementCount())]
        OPS.append({"op": "path", "pts": pts, "pen": self.pen})
    def drawEllipse(self, *a):
        self.p.drawEllipse(*a)
        if len(a) == 3: c, rx, ry = a[0], a[1], a[2]
        else: c, rx, ry = a[0], a[1], a[2]
        OPS.append({"op": "ellipse", "c": [R(c.x()), R(c.y())], "r": [R(rx), R(ry)], "pen": self.pen, "brush": self.brush})
    def drawPolygon(self, poly):
        self.p.drawPolygon(poly)
        OPS.append({"op": "poly", "pts": [[R(q.x()), R(q.y())] for q in poly], "pen": self.pen, "brush": self.brush})
    def drawText(self, *a):
        self.p.drawText(*a)
        if len(a) == 2:
            OPS.append({"op": "text", "at": [R(a[0].x()), R(a[0].y())], "s": a[1], "pen": self.pen, "pt": self.pt(), "bold": self.f.bold()})
        else:
            r = QRectF(a[0]) if not isinstance(a[0], QRectF) else a[0]
            OPS.append({"op": "textr", "r": [R(r.x()), R(r.y()), R(r.width()), R(r.height())], "flags": int(a[1].value) if hasattr(a[1], "value") else int(a[1]),
                        "s": a[2], "pen": self.pen, "bold": self.f.bold(), "pt": self.pt()})
    def pt(self): return R(self.f.pointSizeF()) if self.f.pointSizeF() > 0 else 9.0
    def end(self): self.p.end()


for mod in (an, rg, eg):
    mod.QPainter = Rec


def take():
    global OPS
    o = OPS; OPS = []; return o


def sha(b): return hashlib.sha256(b).hexdigest()
def fl(v): return sha(struct.pack("<%dd" % len(v), *v))


def chart_data(ch):
    if ch is None: return None
    d = dict(names=ch["names"], nlaps=ch["nlaps"], grid=ch["grid"], pos=ch["pos"], lapped=[sorted(x) for x in ch["lapped"]],
             nlapped=ch["nlapped"], status=ch["status"], done=ch["done"], cross=[fl(x) for x in ch["cross"]], crossn=[len(x) for x in ch["cross"]],
             final=ch["final"], laps_down=ch["laps_down"], race_laps=ch["race_laps"], track=ch["track"], ncar=ch["ncar"],
             lapped_cols=sorted(ch["lapped_cols"]))
    return d


def lapid(lp): return [lp.car, lp.num, lp.i0, lp.i1]


def grab(w, size, png):
    w.resize(*size)
    take()
    img = w.grab(); img.save(png)
    return take()


def one(f, pngdir):
    base = os.path.basename(f)[:-4].replace(" ", "_")
    rep = an.Replay(f)
    out = dict(file=os.path.basename(f))
    cums = [an._cum(rep, c) for c in range(rep.ncar)]
    ch = rg.race_chart(rep)
    out["chart"] = chart_data(ch)
    win, hist = rg.race_history(rep, cums)
    out["history"] = dict(win=win, hist=[[[k, g] for k, g in h] for h in hist])
    out["lap_positions"] = rg.lap_positions(rep, cums)
    out["crossings"] = [[R(x) for x in c] for c in rg.crossings(rep)]
    out["durations"] = rg.lap_durations(rep)
    out["display_names"] = rg.display_names(rep)
    try:
        img = rg.race_chart_image(rep, 820, 520, ch=ch); img.save(f"{pngdir}/py_{base}_racechart.png")
        take()
        im = rg.QImage(820, 520, rg.QImage.Format.Format_RGB32)
        p = Rec(im)
        rg.draw_race_chart(p, QRectF(0, 0, 820, 520), ch, rg.track_title(rep)); p.end()
        out["ops_racechart"] = take()
    except Exception as e:
        take(); out["ops_racechart"] = None; out["racechart_error"] = repr(e)
    w = rg.RaceGraphs(rep, an._cum)
    for mode, key in ((1, "history"), (2, "laps")):
        w.mode.setCurrentIndex(mode)
        out["ops_" + key] = grab(w, (1000, 640), f"{pngdir}/py_{base}_{key}.png")
    a = an.AnalyserWindow(f)
    out["selected"] = [lapid(lp) for lp in a.selected()]
    out["rows"] = [[lapid(lp), a.table.item(r, 1).text(), a.table.item(r, 2).text(), a.table.item(r, 3).text(), a.table.isRowHidden(r)] for r, lp in enumerate(a.rows)]
    out["hint"] = a.hint.text()
    out["show_ai"] = a.show_ai.isChecked(); out["show_unf"] = a.show_unf.isChecked()
    out["times"] = [[a.times.item(r, c).text() for c in range(a.times.columnCount())] for r in range(a.times.rowCount())]
    out["reports"] = {name: fn(rep) for name, fn in an.REPORTS}
    g = a.graphs
    out["ops_graphs"] = grab(g, (1000, 560), f"{pngdir}/py_{base}_graphs.png")
    g.cursor = 1234.0
    out["ops_graphs_cursor"] = grab(g, (1000, 560), f"{pngdir}/py_{base}_graphs_cursor.png"); g.cursor = None
    g.x0, g.x1 = 800.0, 2400.0
    out["ops_graphs_zoom"] = grab(g, (1000, 560), f"{pngdir}/py_{base}_graphs_zoom.png"); g.x0, g.x1 = 0.0, g.L
    for k in ("throttle", "brake", "steer", "glat"):
        g.enabled[k] = False
    for k in ("glong", "lateral", "rpm"):
        g.enabled[k] = True
    out["ops_graphs_chans"] = grab(g, (1000, 560), f"{pngdir}/py_{base}_graphs_chans.png")
    m = a.map_full
    out["ops_map"] = grab(m, (800, 600), f"{pngdir}/py_{base}_map.png")
    m.cursor_d = 1500.0
    out["ops_map_cursor"] = grab(m, (800, 600), f"{pngdir}/py_{base}_map_cursor.png"); m.cursor_d = None
    m.speed_diff = True
    out["ops_map_speed"] = grab(m, (800, 600), f"{pngdir}/py_{base}_map_speed.png"); m.speed_diff = False
    sel = a.selected()
    if sel:
        m.anim_t = min(30.0, a._anim_len() * 0.6)
        out["anim_t"] = m.anim_t
        out["ops_map_anim"] = grab(m, (800, 600), f"{pngdir}/py_{base}_map_anim.png"); m.anim_t = None
    out["ops_traction"] = grab(a.circle, (500, 500), f"{pngdir}/py_{base}_traction.png")
    return out


def engine(pngdir):
    C = eg.load_curves()
    out = dict(cases=[])
    gears = [2.23, 1.72, 1.32, 1.09, 0.916]
    w = eg.EngineGraphs()
    for car in ("Lotus", "Honda", "BRM", "Brabham", "Cooper", "Eagle", "Ferrari", "Nobody"):
        for gset, final in ((gears, 4.11), ([2.4, 1.8, 1.4, 1.1, 0.8, 0.7], 3.9)):
            S = eg.summary(C, car, gset, final, 3145.2)
            case = dict(car=car, gears=gset, final=final, rpm_r=3145.2, summary={k: v for k, v in S.items()})
            if car in ("Lotus", "Honda") and gset is gears or car == "BRM":
                w.update_inputs(car, gset, final, 3145.2)
                png = f"{pngdir}/py_engine_{car}_{len(gset)}.png"
                case["ops"] = grab(w, (900, 700), png)
            out["cases"].append(case)
    return out


if __name__ == "__main__":
    rec, outp, pngdir = sys.argv[1:4]
    os.makedirs(pngdir, exist_ok=True)
    files = sorted(glob.glob(rec + "/*.jrt"))
    res = dict(recordings=[one(f, pngdir) for f in files], engine=engine(pngdir), labels=rg._car_labels())
    import gzip
    with gzip.open(outp, "wt", compresslevel=9) as fh:
        json.dump(res, fh, separators=(",", ":"))
    print(len(files), "recordings;", os.path.getsize(outp) // 1000, "kB")
