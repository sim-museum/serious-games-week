# SPDX-License-Identifier: MPL-2.0
# This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
# distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
import math
import os
import time

import numpy as np
from PyQt6.QtCore import QPointF, QRectF, Qt, QTimer, pyqtSignal
from PyQt6.QtGui import QColor, QImage, QMatrix4x4, QPainter, QSurfaceFormat, QVector3D, QVector4D
from PyQt6.QtOpenGL import (QOpenGLBuffer, QOpenGLShader, QOpenGLShaderProgram, QOpenGLTexture,
                            QOpenGLVersionFunctionsFactory, QOpenGLVersionProfile, QOpenGLVertexArrayObject)
from PyQt6.QtOpenGLWidgets import QOpenGLWidget

from .boardview import ASSETS, BoardMarks

GL_FLOAT, GL_TRIANGLES, GL_DEPTH_TEST, GL_BLEND = 0x1406, 0x0004, 0x0B71, 0x0BE2
GL_SRC_ALPHA, GL_ONE_MINUS_SRC_ALPHA, GL_COLOR_BUFFER_BIT, GL_DEPTH_BUFFER_BIT = 0x0302, 0x0303, 0x4000, 0x0100
GL_MULTISAMPLE, GL_CULL_FACE, GL_LEQUAL = 0x809D, 0x0B44, 0x0203

BOARD_HALF = 4.75
BOARD_DEPTH = 0.32
OVERLAY_PX = 1024
MOVE_S, JUMP_S = 0.42, 0.50
LIGHT = QVector3D(-0.42, -0.55, 0.72)


def surface_format():
    f = QSurfaceFormat()
    f.setRenderableType(QSurfaceFormat.RenderableType.OpenGL)
    f.setVersion(4, 1)
    f.setProfile(QSurfaceFormat.OpenGLContextProfile.CoreProfile)
    f.setSamples(8)
    f.setDepthBufferSize(24)
    return f

NOISE = """
float hash(vec3 p) { p = fract(p * 0.3183099 + 0.1); p *= 17.0; return fract(p.x * p.y * p.z * (p.x + p.y + p.z)); }
float noise(vec3 x) {
    vec3 i = floor(x), f = fract(x); f = f * f * (3.0 - 2.0 * f);
    return mix(mix(mix(hash(i), hash(i + vec3(1,0,0)), f.x), mix(hash(i + vec3(0,1,0)), hash(i + vec3(1,1,0)), f.x), f.y),
               mix(mix(hash(i + vec3(0,0,1)), hash(i + vec3(1,0,1)), f.x),
                   mix(hash(i + vec3(0,1,1)), hash(i + vec3(1,1,1)), f.x), f.y), f.z);
}
float fbm(vec3 p) { float a = 0.5, s = 0.0; for (int i = 0; i < 4; i++) { s += a * noise(p); p *= 2.03; a *= 0.5; } return s; }
"""

LIGHTING = """
uniform vec3 eye;
uniform vec3 lightDir;
vec3 shade(vec3 base, vec3 N, vec3 P, float spec, float shin) {
    vec3 L = normalize(lightDir), V = normalize(eye - P), H = normalize(L + V);
    vec3 F = normalize(vec3(0.6, 0.35, 0.55));                       // a weak fill from the other side
    float d = max(dot(N, L), 0.0), f = max(dot(N, F), 0.0);
    float sky = 0.30 + 0.12 * N.z;
    float rim = pow(1.0 - max(dot(N, V), 0.0), 3.0) * 0.10;
    vec3 c = base * (sky + 0.68 * d + 0.14 * f) + vec3(rim) * base;
    c += vec3(1.0, 0.96, 0.88) * spec * pow(max(dot(N, H), 0.0), shin) * (0.2 + d);
    return c;
}
"""

PIECE_VS = """#version 410 core
layout(location = 0) in vec3 pos;
layout(location = 1) in vec3 nrm;
uniform mat4 mvp;
uniform mat4 model;
out vec3 vW; out vec3 vN; out vec3 vO;
void main() {
    vec4 w = model * vec4(pos, 1.0);
    vW = w.xyz; vN = normalize(mat3(model) * nrm); vO = pos;
    gl_Position = mvp * vec4(pos, 1.0);
}
"""

PIECE_FS = """#version 410 core
in vec3 vW; in vec3 vN; in vec3 vO;
out vec4 frag;
uniform vec3 woodA; uniform vec3 woodB; uniform float seed; uniform float alpha;
""" + NOISE + LIGHTING + """
void main() {
    vec3 p = vO + vec3(seed, seed * 1.7, 0.0);
    // turned wood: the grain runs up the piece, the rings show round it
    float r = length(p.xy) * 22.0 + fbm(p * vec3(4.0, 4.0, 0.7)) * 3.0;
    float ring = smoothstep(0.15, 0.5, fract(r)) * smoothstep(1.0, 0.6, fract(r));
    float fine = fbm(vec3(p.x * 60.0, p.y * 60.0, p.z * 3.0));
    float streak = noise(vec3(atan(p.y, p.x) * 6.0, length(p.xy) * 30.0, p.z * 1.5));   // grain lines up the piece
    vec3 base = mix(woodA, woodB, clamp(0.2 * ring + 0.45 * fine + 0.35 * streak, 0.0, 1.0));
    vec3 N = normalize(vN);
    if (!gl_FrontFacing) N = -N;
    frag = vec4(shade(base, N, vW, 0.65, 70.0), alpha);
}
"""

BOARD_VS = """#version 410 core
layout(location = 0) in vec3 pos;
layout(location = 1) in vec3 nrm;
uniform mat4 mvp;
out vec3 vW; out vec3 vN;
void main() { vW = pos; vN = nrm; gl_Position = mvp * vec4(pos, 1.0); }
"""

BOARD_FS = """#version 410 core
in vec3 vW; in vec3 vN;
out vec4 frag;
uniform float half_;
""" + NOISE + LIGHTING + """
vec3 wood(vec3 p, vec3 a, vec3 b) {
    float g = fbm(p) * 0.6 + 0.4 * noise(p * vec3(1.0, 1.0, 3.0));
    float ring = smoothstep(0.2, 0.8, fract(g * 6.0));
    return mix(a, b, 0.6 * ring + 0.4 * fbm(p * 4.0));
}
void main() {
    vec3 N = normalize(vN);
    vec3 base;
    float spec = 0.18;
    if (vW.z < -0.005) {                                             // the frame's sides
        base = wood(vec3(vW.x * 0.6 + vW.y * 0.6, vW.z * 30.0, 2.0), vec3(0.80, 0.56, 0.32), vec3(0.70, 0.46, 0.24)) * 0.9;
    } else if (abs(vW.x) < 4.0 && abs(vW.y) < 4.0) {                // the squares
        vec2 cell = floor(vW.xy + 4.0);
        bool dark = mod(cell.x + cell.y, 2.0) < 0.5;                 // a1 dark
        vec3 q = vec3(vW.xy, cell.x * 7.0 + cell.y * 13.0);
        if (dark) base = wood(vec3(q.x * 0.35, q.y * 7.0, q.z), vec3(0.80, 0.55, 0.32), vec3(0.72, 0.47, 0.26));
        else      base = wood(vec3(q.x * 7.0, q.y * 0.35, q.z), vec3(1.00, 0.86, 0.66), vec3(0.95, 0.79, 0.58));
        vec2 e = min(fract(vW.xy + 4.0), 1.0 - fract(vW.xy + 4.0));
        base *= mix(0.82, 1.0, smoothstep(0.0, 0.012, min(e.x, e.y)));  // a fine seam between squares
        spec = 0.22;
    } else if (max(abs(vW.x), abs(vW.y)) < 4.06) {                   // a dark inlay round the squares
        base = vec3(0.36, 0.22, 0.12);
    } else {                                                         // the frame
        bool along = abs(vW.y) > abs(vW.x);
        vec3 q = along ? vec3(vW.x * 0.25, vW.y * 5.0, 3.0) : vec3(vW.x * 5.0, vW.y * 0.25, 5.0);
        base = wood(q, vec3(0.93, 0.68, 0.42), vec3(0.85, 0.60, 0.35));
    }
    frag = vec4(shade(base, N, vW, spec, 30.0), 1.0);
}
"""

FLAT_VS = """#version 410 core
layout(location = 0) in vec3 pos;
layout(location = 1) in vec2 uv;
uniform mat4 mvp;
out vec2 vUV; out vec3 vW;
void main() { vUV = uv; vW = pos; gl_Position = mvp * vec4(pos, 1.0); }
"""

OVERLAY_FS = """#version 410 core
in vec2 vUV; in vec3 vW;
out vec4 frag;
uniform sampler2D tex;
void main() { frag = texture(tex, vUV); }
"""

SHADOW_FS = """#version 410 core
in vec2 vUV; in vec3 vW;
out vec4 frag;
uniform float strength;
void main() {
    float r = length(vUV * 2.0 - 1.0);
    frag = vec4(0.06, 0.04, 0.02, strength * (1.0 - smoothstep(0.25, 1.0, r)));
}
"""

TABLE_FS = """#version 410 core
in vec2 vUV; in vec3 vW;
out vec4 frag;
""" + NOISE + """
void main() {
    float n = fbm(vec3(vW.xy * 0.35, 1.0)) * 0.5 + fbm(vec3(vW.xy * 3.0, 2.0)) * 0.15;
    float fade = 1.0 - smoothstep(6.0, 22.0, length(vW.xy));
    vec3 c = mix(vec3(0.17, 0.20, 0.25), vec3(0.28, 0.32, 0.38), n) * (0.55 + 0.45 * fade);
    frag = vec4(c, 1.0);
}
"""

def _rounded_outline(half, radius, n=12):
    pts = []
    for cx, cy, a0 in ((half - radius, half - radius, 0), (-half + radius, half - radius, 90),
                       (-half + radius, -half + radius, 180), (half - radius, -half + radius, 270)):
        for k in range(n + 1):
            a = math.radians(a0 + 90 * k / n)
            pts.append((cx + radius * math.cos(a), cy + radius * math.sin(a)))
    return pts


def board_mesh():
    tris = []
    top = _rounded_outline(BOARD_HALF - 0.04, 0.26)
    mid = _rounded_outline(BOARD_HALF, 0.30)
    n = len(top)
    for k in range(n):
        a, b = top[k], top[(k + 1) % n]
        tris += [((0, 0, 0), (0, 0, 1)), ((a[0], a[1], 0), (0, 0, 1)), ((b[0], b[1], 0), (0, 0, 1))]
    for k in range(n):
        a0, b0, a1, b1 = top[k], top[(k + 1) % n], mid[k], mid[(k + 1) % n]
        nx, ny = (a1[0] + b1[0]) / 2, (a1[1] + b1[1]) / 2
        ln = math.hypot(nx, ny) or 1.0
        side = (nx / ln, ny / ln, 0.0)
        ch = (nx / ln * 0.7, ny / ln * 0.7, 0.7)
        quad = lambda p, q, r, s, nn: [(p, nn), (q, nn), (r, nn), (p, nn), (r, nn), (s, nn)]
        tris += quad((a0[0], a0[1], 0), (a1[0], a1[1], -0.04), (b1[0], b1[1], -0.04), (b0[0], b0[1], 0), ch)
        tris += quad((a1[0], a1[1], -0.04), (a1[0], a1[1], -BOARD_DEPTH), (b1[0], b1[1], -BOARD_DEPTH),
                     (b1[0], b1[1], -0.04), side)
    pos = np.array([p for p, _ in tris], np.float32)
    nrm = np.array([q for _, q in tris], np.float32)
    return pos, nrm


def quad_mesh(x0, y0, x1, y1, z, flip=False):
    u0, u1 = (1.0, 0.0) if flip else (0.0, 1.0)
    pts = [((x0, y0, z), (u0, u0)), ((x1, y0, z), (u1, u0)), ((x1, y1, z), (u1, u1)),
           ((x0, y0, z), (u0, u0)), ((x1, y1, z), (u1, u1)), ((x0, y1, z), (u0, u1))]
    return np.array([p for p, _ in pts], np.float32), np.array([u for _, u in pts], np.float32)


_PIECES = {}


def piece_meshes():
    if not _PIECES:
        d = np.load(os.path.join(ASSETS, "board3d", "pieces.npz"))
        for k in "KQRBNP":
            _PIECES[k] = (d[k + "_pos"], d[k + "_nrm"])
    return _PIECES


SEED = {"P": 1.3, "R": 2.9, "N": 4.1, "B": 6.7, "Q": 8.2, "K": 9.6}
HEIGHT = {"P": 0.79, "R": 0.88, "N": 1.06, "B": 1.10, "Q": 1.33, "K": 1.50}
RADIUS = {"P": 0.29, "R": 0.32, "N": 0.30, "B": 0.30, "Q": 0.34, "K": 0.35}
WOOD = {"w": (QVector3D(1.0, 0.80, 0.60), QVector3D(0.93, 0.70, 0.50)),
        "b": (QVector3D(0.52, 0.26, 0.14), QVector3D(0.36, 0.16, 0.08))}


def square_xy(i):
    r, c = i >> 3, i & 7
    return c - 3.5, 3.5 - r


def _ease(t):
    return t * t * (3 - 2 * t)


class _Mesh:
    def __init__(self, prog, arrays, sizes):
        data = np.hstack([a.reshape(len(a), -1) for a in arrays]).astype(np.float32)
        self.count = len(data)
        self.vao = QOpenGLVertexArrayObject()
        self.vao.create()
        self.vao.bind()
        self.vbo = QOpenGLBuffer(QOpenGLBuffer.Type.VertexBuffer)
        self.vbo.create()
        self.vbo.bind()
        raw = data.tobytes()
        self.vbo.allocate(raw, len(raw))
        stride = data.shape[1] * 4
        off = 0
        for loc, n in enumerate(sizes):
            prog.enableAttributeArray(loc)
            prog.setAttributeBuffer(loc, GL_FLOAT, off, n, stride)
            off += n * 4
        self.vao.release()
        self.vbo.release()

    def draw(self, gl):
        self.vao.bind()
        gl.glDrawArrays(GL_TRIANGLES, 0, self.count)
        self.vao.release()


class Board3D(BoardMarks, QOpenGLWidget):
    clicked = pyqtSignal(int)
    hovered = pyqtSignal(int)
    gl_failed = pyqtSignal(str)
    style = "3d"

    def __init__(self, parent=None):
        super().__init__(parent)
        self.setFormat(surface_format())
        self.setMinimumSize(420, 360)
        self.setMouseTracking(True)
        self._init_state()
        self.failed = None
        self.gl = None
        self._shown = list(self.board)
        self._anim = None
        self._drag = None
        self._dropped = None
        self._press = None
        self._overlay_key = None
        self._timer = QTimer(self)
        self._timer.setInterval(15)
        self._timer.timeout.connect(self._tick)
        self.distance = None
        self.zoom = 1.0
        self.yaw = 0.0
        self.tilt = 0.0
        self._orbit = None

    def _matrices(self, w=None, h=None):
        w = w or max(1, self.width())
        h = h or max(1, self.height())
        aspect = w / h
        elev = math.radians(max(20.0, min(88.0, 57.0 + self.tilt)))
        target = QVector3D(0.0, 0.25 if self.orient == "w" else -0.25, 0.0)
        az = math.radians(self.yaw + (0.0 if self.orient == "w" else 180.0))

        def build(dist):
            dirv = QVector3D(math.sin(az) * math.cos(elev), -math.cos(az) * math.cos(elev), math.sin(elev))
            eye = target + dirv * dist
            view = QMatrix4x4()
            view.lookAt(eye, target, QVector3D(0, 0, 1))
            proj = QMatrix4x4()
            proj.perspective(28.0, aspect, 0.5, 200.0)
            return proj, view, eye

        pts = [QVector3D(sx * (BOARD_HALF + 0.05), sy * (BOARD_HALF + 0.05), 0) for sx in (-1, 1) for sy in (-1, 1)]
        pts += [QVector3D(sx * 3.5, sy * 3.5, 1.5) for sx in (-1, 1) for sy in (-1, 1)]
        lo, hi = 5.0, 80.0
        for _ in range(40):
            mid = (lo + hi) / 2
            proj, view, _eye = build(mid)
            m = proj * view
            fits = True
            for p in pts:
                v = m.map(QVector4D(p, 1.0))
                if v.w() <= 0 or abs(v.x() / v.w()) > 0.97 or abs(v.y() / v.w()) > 0.95:
                    fits = False
                    break
            lo, hi = (lo, mid) if fits else (mid, hi)
        self.distance = hi
        return build(hi * self.zoom)

    def _ray(self, x, y):
        proj, view, eye = self._matrices()
        inv, ok = (proj * view).inverted()
        nx, ny = 2.0 * x / max(1, self.width()) - 1.0, 1.0 - 2.0 * y / max(1, self.height())
        a = inv.map(QVector4D(nx, ny, -1.0, 1.0))
        b = inv.map(QVector4D(nx, ny, 1.0, 1.0))
        a3 = QVector3D(a.x() / a.w(), a.y() / a.w(), a.z() / a.w())
        b3 = QVector3D(b.x() / b.w(), b.y() / b.w(), b.z() / b.w())
        return a3, (b3 - a3).normalized()

    def _plane_point(self, x, y, z=0.0):
        o, d = self._ray(x, y)
        if abs(d.z()) < 1e-6:
            return None
        t = (z - o.z()) / d.z()
        return (o.x() + d.x() * t, o.y() + d.y() * t) if t > 0 else None

    def square_at(self, x, y):
        o, d = self._ray(x, y)
        best, best_t = None, 1e9
        for i in range(64):
            piece = self.board[i]
            if not piece:
                continue
            k = piece[1].upper()
            cx, cy = square_xy(i)
            ox, oy = o.x() - cx, o.y() - cy
            a = d.x() ** 2 + d.y() ** 2
            b = 2 * (ox * d.x() + oy * d.y())
            c = ox * ox + oy * oy - RADIUS[k] ** 2
            disc = b * b - 4 * a * c
            if a < 1e-9 or disc < 0:
                continue
            for t in sorted(((-b - math.sqrt(disc)) / (2 * a), (-b + math.sqrt(disc)) / (2 * a))):
                z = o.z() + d.z() * t
                if t > 0 and 0 <= z <= HEIGHT[k]:
                    if t < best_t:
                        best, best_t = i, t
                    break
        if best is not None:
            return best
        p = self._plane_point(x, y)
        if p is None:
            return None
        c, rr = int(math.floor(p[0] + 4)), int(math.floor(4 - p[1]))
        if not (0 <= c < 8 and 0 <= rr < 8):
            return None
        return rr * 8 + c

    def wheelEvent(self, ev):
        self.zoom = max(0.45, min(1.0, self.zoom * (0.9 if ev.angleDelta().y() > 0 else 1.0 / 0.9)))
        self.update()

    def mouseDoubleClickEvent(self, ev):
        if ev.button() == Qt.MouseButton.RightButton:
            self.zoom, self.yaw, self.tilt = 1.0, 0.0, 0.0
            self.update()

    def mousePressEvent(self, ev):
        if ev.button() == Qt.MouseButton.RightButton:
            self._orbit = (ev.position(), self.yaw, self.tilt)
            return
        if ev.button() != Qt.MouseButton.LeftButton:
            return
        i = self.square_at(ev.position().x(), ev.position().y())
        if i is None:
            return
        self._press = (i, ev.position())
        self.clicked.emit(i)
        if self.selected == i and self.board[i]:
            self._drag = {"sq": i, "piece": self.board[i], "at": square_xy(i), "moved": False}

    def mouseMoveEvent(self, ev):
        pos = ev.position()
        if self._orbit is not None and ev.buttons() & Qt.MouseButton.RightButton:
            p0, yaw0, tilt0 = self._orbit
            self.yaw = max(-60.0, min(60.0, yaw0 + (pos.x() - p0.x()) * 0.25))
            self.tilt = max(-30.0, min(28.0, tilt0 - (pos.y() - p0.y()) * 0.2))
            self.update()
            return
        if self._drag is not None and ev.buttons() & Qt.MouseButton.LeftButton:
            if not self._drag["moved"] and (pos - self._press[1]).manhattanLength() < 6:
                return
            p = self._plane_point(pos.x(), pos.y(), 0.35)
            if p is not None:
                self._drag["at"], self._drag["moved"] = p, True
                self.update()
            return
        i = self.square_at(pos.x(), pos.y())
        i = -1 if i is None else i
        if i != self._hover:
            self._hover = i
            self.hovered.emit(i)

    def mouseReleaseEvent(self, ev):
        if ev.button() == Qt.MouseButton.RightButton:
            self._orbit = None
            return
        drag, self._drag = self._drag, None
        if drag is None or not drag["moved"]:
            self.update()
            return
        p = self._plane_point(ev.position().x(), ev.position().y(), 0.35)
        target = None
        if p is not None:
            c, rr = int(math.floor(p[0] + 4)), int(math.floor(4 - p[1]))
            if 0 <= c < 8 and 0 <= rr < 8:
                target = rr * 8 + c
        if target is not None and target != drag["sq"]:
            self._dropped = (drag["sq"], target)
            self.clicked.emit(target)
        self.update()

    def leaveEvent(self, _ev):
        if self._hover != -1:
            self._hover = -1
            self.hovered.emit(-1)

    def _notice_change(self):
        new, old = list(self.board), self._shown
        if new == old:
            return
        self._shown = new
        m = self.last
        dropped, self._dropped = self._dropped, None
        if (m is None or not old[m.frm] or new[m.frm] == old[m.frm] or new[m.to] is None
                or (dropped and dropped == (m.frm, m.to))):
            self._anim = None
            return
        gone = {i: old[i] for i in range(64) if old[i] and i != m.frm and new[i] != old[i]}
        if sum(1 for i in range(64) if old[i] != new[i]) > 4:
            self._anim = None
            return
        knight = old[m.frm][1].lower() == "n"
        self._anim = {"frm": m.frm, "to": m.to, "piece": old[m.frm], "landed": new[m.to], "gone": gone,
                      "t0": time.monotonic(), "dur": JUMP_S if knight else MOVE_S, "knight": knight}
        self._timer.start()

    def _tick(self):
        if self._anim is None or time.monotonic() - self._anim["t0"] > self._anim["dur"]:
            self._anim = None
            self._timer.stop()
        self.update()

    def animating(self):
        return self._anim is not None

    def initializeGL(self):
        try:
            prof = QOpenGLVersionProfile()
            prof.setVersion(4, 1)
            prof.setProfile(QSurfaceFormat.OpenGLContextProfile.CoreProfile)
            self.gl = QOpenGLVersionFunctionsFactory.get(prof, self.context())
            if self.gl is None:
                raise RuntimeError("OpenGL 4.1 is not available")
            self.renderer = Renderer(self.gl)
            self.context().aboutToBeDestroyed.connect(self.cleanup_gl)
        except Exception as e:
            self.failed = str(e)
            QTimer.singleShot(0, lambda: self.gl_failed.emit(self.failed))

    def cleanup_gl(self):
        r = getattr(self, "renderer", None)
        if r is None:
            return
        try:
            self.makeCurrent()
            r.destroy()
            self.doneCurrent()
        except RuntimeError:
            pass
        self.renderer = None
        self.gl = None

    def paintGL(self):
        if self.failed or self.gl is None or getattr(self, "renderer", None) is None:
            return
        self._notice_change()
        dpr = self.devicePixelRatioF()
        self.renderer.draw(self, int(self.width() * dpr), int(self.height() * dpr))

    def overlay_image(self):
        img = QImage(OVERLAY_PX, OVERLAY_PX, QImage.Format.Format_RGBA8888)
        img.fill(Qt.GlobalColor.transparent)
        s = OVERLAY_PX / (2 * BOARD_HALF)
        m = BOARD_HALF - 4.0
        p = QPainter(img)
        p.setRenderHints(QPainter.RenderHint.Antialiasing | QPainter.RenderHint.TextAntialiasing)
        p.scale(s, s)
        p.translate(m, m)
        targets = self._targets()
        hint_to = {mv.to for mv in self.hints}
        for dr in range(8):
            for dc in range(8):
                cell = QRectF(dc, dr, 1, 1)
                i = self._sq(dc, dr)
                self._marks(p, cell, i, targets, hint_to)
                self._marks_over(p, cell, i, targets, hint_to)
        ink = QColor(255, 246, 228, 225)
        files = "ABCDEFGH" if self.orient == "w" else "HGFEDCBA"
        for k in range(8):
            self._text(p, QRectF(k, 8.08, 1, 0.6), files[k], ink, fill=0.55)
            rank = 8 - k if self.orient == "w" else k + 1
            self._text(p, QRectF(-0.68, k + 0.2, 0.6, 0.6), str(rank), ink, fill=0.55)
        centre = lambda i: QPointF(self._rc(i)[0] + 0.5, self._rc(i)[1] + 0.5)
        self._all_arrows(p, centre, 1.0)
        p.end()
        return img

    def _overlay_state(self):
        return (tuple(self.board), self.orient, self.last and (self.last.frm, self.last.to), self.selected,
                tuple((m.to, m.kind) for m in self.targets), self.show_targets, tuple(m.to for m in self.hints),
                tuple(sorted(self.book.items())), tuple(sorted(self.book_to.items())), tuple(self.preview),
                tuple(sorted(self.zones.items())), tuple(self.arrows), tuple(self.cands), tuple(sorted(self.heat.items())),
                self.pad_cursor, self.pad_cursor_live)


class Renderer:

    def __init__(self, gl):
        self.gl = gl
        self.piece_prog = self._prog(PIECE_VS, PIECE_FS)
        self.board_prog = self._prog(BOARD_VS, BOARD_FS)
        self.overlay_prog = self._prog(FLAT_VS, OVERLAY_FS)
        self.shadow_prog = self._prog(FLAT_VS, SHADOW_FS)
        self.table_prog = self._prog(FLAT_VS, TABLE_FS)
        self.pieces = {k: _Mesh(self.piece_prog, [pos, nrm], (3, 3)) for k, (pos, nrm) in piece_meshes().items()}
        bp, bn = board_mesh()
        self.board = _Mesh(self.board_prog, [bp, bn], (3, 3))
        h = BOARD_HALF
        self.overlay_w = _Mesh(self.overlay_prog, list(quad_mesh(-h, -h, h, h, 0.003)), (3, 2))
        self.overlay_b = _Mesh(self.overlay_prog, list(quad_mesh(-h, -h, h, h, 0.003, flip=True)), (3, 2))
        self.shadow = _Mesh(self.shadow_prog, list(quad_mesh(-1, -1, 1, 1, 0.004)), (3, 2))
        self.table = _Mesh(self.table_prog, list(quad_mesh(-40, -40, 40, 40, -BOARD_DEPTH)), (3, 2))
        self.tex = None
        self.tex_key = None

    def destroy(self):
        meshes = list(self.pieces.values()) + [self.board, self.overlay_w, self.overlay_b, self.shadow, self.table]
        for m in meshes:
            m.vbo.destroy()
            m.vao.destroy()
        if self.tex is not None:
            self.tex.destroy()
        for p in (self.piece_prog, self.board_prog, self.overlay_prog, self.shadow_prog, self.table_prog):
            p.removeAllShaders()
        self.pieces, self.tex = {}, None

    def _prog(self, vs, fs):
        p = QOpenGLShaderProgram()
        if not p.addShaderFromSourceCode(QOpenGLShader.ShaderTypeBit.Vertex, vs):
            raise RuntimeError("vertex shader: " + p.log())
        if not p.addShaderFromSourceCode(QOpenGLShader.ShaderTypeBit.Fragment, fs):
            raise RuntimeError("fragment shader: " + p.log())
        if not p.link():
            raise RuntimeError("link: " + p.log())
        return p

    def _overlay(self, w):
        key = w._overlay_state()
        if key != self.tex_key or self.tex is None:
            img = w.overlay_image().mirrored(False, True)
            if self.tex is not None:
                self.tex.destroy()
            self.tex = QOpenGLTexture(img, QOpenGLTexture.MipMapGeneration.GenerateMipMaps)
            self.tex.setMinificationFilter(QOpenGLTexture.Filter.LinearMipMapLinear)
            self.tex.setMagnificationFilter(QOpenGLTexture.Filter.Linear)
            self.tex.setMaximumAnisotropy(8.0)
            self.tex_key = key
        return self.tex

    def draw(self, w, pw, ph):
        gl = self.gl
        gl.glViewport(0, 0, pw, ph)
        gl.glClearColor(0.17, 0.2, 0.25, 1.0)
        gl.glClear(GL_COLOR_BUFFER_BIT | GL_DEPTH_BUFFER_BIT)
        gl.glEnable(GL_DEPTH_TEST)
        gl.glDepthFunc(GL_LEQUAL)
        gl.glEnable(GL_MULTISAMPLE)
        gl.glDisable(GL_CULL_FACE)
        proj, view, eye = w._matrices(pw, ph)
        vp = proj * view

        def common(prog):
            prog.bind()
            prog.setUniformValue("mvp", vp)
            prog.setUniformValue("eye", eye)
            prog.setUniformValue("lightDir", LIGHT)

        self.table_prog.bind()
        self.table_prog.setUniformValue("mvp", vp)
        self.table.draw(gl)
        common(self.board_prog)
        self.board_prog.setUniformValue("half_", 1.0 * BOARD_HALF)
        self.board.draw(gl)
        gl.glEnable(GL_BLEND)
        gl.glBlendFuncSeparate(GL_SRC_ALPHA, GL_ONE_MINUS_SRC_ALPHA, 0, 1)
        gl.glDepthMask(False)
        tex = self._overlay(w)
        self.overlay_prog.bind()
        self.overlay_prog.setUniformValue("mvp", vp)
        tex.bind(0)
        self.overlay_prog.setUniformValue("tex", 0)
        (self.overlay_w if w.orient == "w" else self.overlay_b).draw(gl)
        tex.release()
        placed = self._placed(w)
        self.shadow_prog.bind()
        sx, sy = -LIGHT.x() * 0.16, -LIGHT.y() * 0.16
        for piece, x, y, z, rot, alpha in placed:
            k = piece[1].upper()
            r = RADIUS[k] * (1.55 + 0.5 * z)
            m = QMatrix4x4()
            m.translate(x + sx * (1 + z), y + sy * (1 + z), 0)
            m.scale(r, r * 1.05, 1)
            self.shadow_prog.setUniformValue("mvp", vp * m)
            self.shadow_prog.setUniformValue("strength", 1.0 * 0.42 * alpha / (1.0 + 1.8 * z))
            self.shadow.draw(gl)
        gl.glDepthMask(True)
        common(self.piece_prog)
        for piece, x, y, z, rot, alpha in placed:
            k = piece[1].upper()
            m = QMatrix4x4()
            m.translate(x, y, z)
            m.rotate(rot, 0, 0, 1)
            a, b = WOOD[piece[0]]
            self.piece_prog.setUniformValue("mvp", vp * m)
            self.piece_prog.setUniformValue("model", m)
            self.piece_prog.setUniformValue("woodA", a)
            self.piece_prog.setUniformValue("woodB", b)
            self.piece_prog.setUniformValue("seed", 1.0 * SEED[k] + (0.0 if piece[0] == "w" else 5.3))
            self.piece_prog.setUniformValue("alpha", 1.0 * alpha)
            self.pieces[k].draw(gl)
        gl.glDisable(GL_BLEND)

    @staticmethod
    def _rot(piece):
        if piece[1].lower() != "n":
            return 0.0
        return -20.0 if piece[0] == "w" else 160.0

    def _placed(self, w):
        out = []
        anim, drag = w._anim, w._drag
        t = 1.0
        if anim is not None:
            t = min(1.0, (time.monotonic() - anim["t0"]) / anim["dur"])
        for i in range(64):
            piece = w.board[i]
            if anim is not None and i == anim["to"]:
                continue
            if drag is not None and drag["moved"] and i == drag["sq"]:
                continue
            if piece:
                x, y = square_xy(i)
                out.append((piece, x, y, 0.0, self._rot(piece), 1.0))
        if anim is not None:
            for i, piece in anim["gone"].items():
                x, y = square_xy(i)
                out.append((piece, x, y, 0.0, self._rot(piece), max(0.0, min(1.0, (1.0 - t) / 0.15))))
            (x0, y0), (x1, y1) = square_xy(anim["frm"]), square_xy(anim["to"])
            e = _ease(t)
            dist = math.hypot(x1 - x0, y1 - y0)
            lift = (0.55 if anim["knight"] else min(0.45, 0.18 + 0.06 * dist)) * math.sin(math.pi * t)
            piece = anim["piece"] if t < 1.0 else anim["landed"]
            out.append((piece, x0 + (x1 - x0) * e, y0 + (y1 - y0) * e, lift, self._rot(piece), 1.0))
        if drag is not None and drag["moved"]:
            x, y = drag["at"]
            out.append((drag["piece"], x, y, 0.35, self._rot(drag["piece"]), 1.0))
        out.sort(key=lambda o: o[5] < 1.0)
        return out
