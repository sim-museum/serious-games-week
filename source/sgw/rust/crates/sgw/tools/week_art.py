#!/usr/bin/env python3
# SPDX-License-Identifier: MPL-2.0
# This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
# distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
import sys, struct, os, math
import numpy as np
from PIL import Image
from scipy import ndimage

def opt(name, d):
    for a in sys.argv[4:]:
        if a.startswith(name + "="):
            return type(d)(a.split("=", 1)[1])
    return d

import re
DRIVER_RE = re.compile(r"(helm|helblack|face$|suit|arms|arm2|hand|hnd|hn3|neck|knee|hokne|eknee|driver|lotbody|lotsho|312body|b24body|300body|115body|t1gbod2|t1gsh2|benglo)", re.I)
DRIVER_KEEP = set()
DROP = []


def load_car(d):
    tris, uvs, cols, tex = [], [], [], []
    names = {}
    lines = open(os.path.join(d, "car.tri")).read().split("\n")
    lines = [l for l in lines if l.strip()]
    for i in range(0, len(lines) - 2, 3):
        t3 = [l.split() for l in lines[i:i + 3]]
        tn = t3[0][0]
        if opt("nodriver", 0) or opt("only", ""):
            isdrv = DRIVER_RE.search(tn) is not None and tn not in DRIVER_KEEP
            if (opt("nodriver", 0) and isdrv) or (opt("only", "") == "driver" and not isdrv):
                DROP.append(len(tris))
        P = [[float(x) for x in t[1:4]] for t in t3]
        tris.append([[p[0], -p[2], p[1]] for p in P])
        uvs.append([[float(t[4]), float(t[5])] for t in t3])
        cols.append([[float(x) for x in t[6:9]] for t in t3])
        if tn == "-":
            tex.append(-1)
        else:
            if tn not in names:
                b = open(os.path.join(d, tn + ".rgba"), "rb").read()
                w, h = struct.unpack("<II", b[:8])
                names[tn] = (len(names), np.frombuffer(b[8:], np.uint8).reshape(h, w, 4).astype(np.float32) / 255)
            tex.append(names[tn][0])
    texl = [None] * len(names)
    bl = opt("blur", 0.0)
    for k, (i, a) in names.items():
        if bl > 0:
            a = a.copy()
            sg = bl * max(a.shape[:2]) / 100
            pm = a[..., :3] * a[..., 3:4]
            pm = np.stack([ndimage.gaussian_filter(pm[..., k2], sg, mode="wrap") for k2 in range(3)], -1)
            al = ndimage.gaussian_filter(a[..., 3], sg, mode="wrap")
            a[..., :3] = pm / np.maximum(al[..., None], 1e-4)
        texl[i] = a
    tris = np.array(tris, np.float64)
    st = math.radians(opt("steer", 0.0))
    wp = os.path.join(d, "wheels.txt")
    if st and os.path.exists(wp):
        for ln in open(wp):
            x, y, z, r, hw, front = [float(v) for v in ln.split()]
            if not front: continue
            C = np.array([x, -z, y])
            q = tris - C
            inside = ((np.hypot(q[..., 0], q[..., 2]) <= r * 1.12) & (np.abs(q[..., 1]) <= hw + 0.12)).all(1)
            cs, sn = math.cos(st), math.sin(st)
            R = np.array([[cs, -sn, 0], [sn, cs, 0], [0, 0, 1]])
            tris[inside] = (q[inside] @ R.T) + C
    return tris, np.array(uvs), np.array(cols), np.array(tex), texl

def load_mesh(path):
    V, F, C = [], [], []
    for ln in open(path):
        t = ln.split()
        if t and t[0] == "v": V.append([float(x) for x in t[1:4]])
        elif t and t[0] == "f":
            F.append([int(t[1]) - 1, int(t[2]) - 1, int(t[3]) - 1]); C.append([int(x) / 255 for x in t[4:7]])
    V = np.array(V); F = np.array(F)
    tris = V[F]
    tris[:, :, 1] *= -1
    cols = np.repeat(np.array(C)[:, None, :], 3, axis=1)
    return tris, np.zeros((len(F), 3, 2)), cols, -np.ones(len(F), int), []

DISC_PROFILE = [(0.0, 0.0050), (0.04, 0.0048), (0.08, 0.0040), (0.105, 0.0028), (0.120, 0.0012), (0.128, -0.0008),
    (0.1330, -0.0035), (0.1360, -0.0075), (0.1370, -0.0120), (0.1365, -0.0175), (0.1350, -0.0225), (0.1325, -0.0258),
    (0.1290, -0.0272), (0.1255, -0.0262), (0.1235, -0.0230), (0.1228, -0.0160), (0.1222, -0.0090), (0.1200, -0.0040),
    (0.1150, -0.0010), (0.0900, 0.0012), (0.0500, 0.0024), (0.0, 0.0028)]

def load_hammer():
    tris, cols = [], []
    n = 96
    tilt = math.radians(opt("tilt", 60.0))
    Rf = np.array([[1, 0, 0], [0, 1, 0], [0, 0, -1.0]]) @ np.array([[1, 0, 0], [0, -1, 0], [0, 0, 1.0]])
    Rt = np.array([[1, 0, 0], [0, math.cos(tilt), -math.sin(tilt)], [0, math.sin(tilt), math.cos(tilt)]])
    sp = math.radians(opt("spin", 0.0))
    Rz = np.array([[math.cos(sp), -math.sin(sp), 0], [math.sin(sp), math.cos(sp), 0], [0, 0, 1]])
    Rd = Rz @ Rt @ Rf
    D = np.array([0.0, 0.0, 2.0])
    k = opt("disc", 1.0)
    for i in range(n):
        a0, a1 = 2 * math.pi * i / n, 2 * math.pi * (i + 1) / n
        for j in range(len(DISC_PROFILE) - 1):
            q = []
            for ang, kk in ((a0, j), (a1, j), (a1, j + 1), (a0, j + 1)):
                r, h = DISC_PROFILE[kk]
                q.append(D + Rd @ (np.array([r * math.cos(ang), r * math.sin(ang), h]) * k))
            for t in ((q[0], q[1], q[2]), (q[0], q[2], q[3])):
                tris.append(t); cols.append([[0.98, 0.98, 0.95]] * 3)
    if opt("wide", 0.30) <= 0:
        tris = np.array(tris, np.float64)
        return tris, np.zeros((len(tris), 3, 2)), np.array(cols), -np.ones(len(tris), int), []
    m = 160
    blue = np.array([0.25, 0.55, 1.0]); paper = np.array([0.97, 0.94, 0.86])
    far, top, drift, wide = opt("far", 34.0), opt("top", 7.0), opt("drift", 6.0), opt("wide", 0.30)
    def path(s):
        u = 1 - s
        return np.array([0.25 + far * u, -drift * math.sin(math.pi * u * 0.8) ** 1.2, 2.0 + top * math.sin(math.pi * min(u * 1.15, 1.0))])
    gap = opt("gap", 0.18)
    ss_ = np.linspace(0, 1, m + 1)
    pts = [path(s) for s in ss_]
    for i in range(m):
        s0, s1 = ss_[i], ss_[i + 1]
        if np.linalg.norm(pts[i + 1] - D) < gap: break
        tdir = pts[i + 1] - pts[i]; tdir /= np.linalg.norm(tdir)
        bank = tilt * s1 ** 2
        side = np.cross(tdir, [0, 0, 1.0]); side /= np.linalg.norm(side)
        upv = np.cross(side, tdir)
        w0 = side * math.cos(tilt * s0 ** 2) + upv * math.sin(tilt * s0 ** 2)
        w1 = side * math.cos(bank) + upv * math.sin(bank)
        h0, h1 = wide / 2 * (0.35 + 0.65 * s0), wide / 2 * (0.35 + 0.65 * s1)
        a, b, c, d = pts[i] - w0 * h0, pts[i] + w0 * h0, pts[i + 1] + w1 * h1, pts[i + 1] - w1 * h1
        fade = opt("fade", 0.75) * (1 - s0) ** 1.5
        col = blue * (1 - fade) + paper * fade
        for t in ((a, b, c), (a, c, d)):
            tris.append(t); cols.append([col] * 3)
    tris = np.array(tris, np.float64)
    return tris, np.zeros((len(tris), 3, 2)), np.array(cols), -np.ones(len(tris), int), []

def rot(yaw, pitch, roll):
    cy, sy = math.cos(yaw), math.sin(yaw)
    cp, sp = math.cos(pitch), math.sin(pitch)
    cr, sr = math.cos(roll), math.sin(roll)
    Rz = np.array([[cy, -sy, 0], [sy, cy, 0], [0, 0, 1]])
    Ry = np.array([[cp, 0, sp], [0, 1, 0], [-sp, 0, cp]])
    Rx = np.array([[1, 0, 0], [0, cr, -sr], [0, sr, cr]])
    return Rz @ Ry.T @ Rx

def still(src, out):
    import glob
    files = sorted(glob.glob(os.path.join(src, "*.png"))) if os.path.isdir(src) else src.split(",")
    fr = np.stack([np.asarray(Image.open(f).convert("RGB"), np.float32) / 255 for f in files])
    img = fr.mean(0) if opt("avg", 1) else fr[min(opt("ref", 0), len(fr) - 1)]
    h, w = img.shape[:2]
    im = Image.fromarray((img.clip(0, 1) * 255 + 0.5).astype(np.uint8))
    cx, cy = opt("cx", 0.5) * w, opt("cy", 0.5) * h
    im = im.rotate(opt("roll", 0.0), resample=Image.BICUBIC, center=(cx, cy))
    s = opt("side", 0.5) * h
    im = im.crop((int(cx - s / 2), int(cy - s / 2), int(cx + s / 2), int(cy + s / 2)))
    size = opt("size", 512)
    im = im.resize((size, size), Image.LANCZOS)
    a = np.asarray(im, np.float32) / 255
    lum = (a * [0.3, 0.59, 0.11]).sum(-1, keepdims=True)
    a = lum + (a - lum) * opt("sat", 1.0)
    a = a * (1 - opt("warm", 0.0)) + a * np.array([0.97, 0.94, 0.86]) / 0.94 * opt("warm", 0.0)
    Y, X = np.mgrid[0:size, 0:size] / (size - 1) - 0.5
    a = a * (1 - opt("vig", 0.0) * (np.sqrt(X * X + Y * Y) / 0.7071) ** 2)[..., None]
    r, lw = opt("rad", 0.05) * size, opt("line", 2.0)
    qx = np.maximum(np.abs(X * (size - 1)) - (size / 2 - r), 0)
    qy = np.maximum(np.abs(Y * (size - 1)) - (size / 2 - r), 0)
    d = np.where((qx > 0) & (qy > 0), r - np.sqrt(qx * qx + qy * qy), size / 2 - np.maximum(np.abs(X), np.abs(Y)) * (size - 1))
    alpha = np.clip(d + 0.5, 0, 1)
    inkw = np.clip(lw + 0.5 - d, 0, 1)[..., None]
    ink = np.array([0.17, 0.15, 0.13])
    a = a * (1 - inkw) + ink * inkw
    o = np.concatenate([a.clip(0, 1), alpha[..., None]], -1)
    Image.fromarray((o * 255 + 0.5).astype(np.uint8), "RGBA").save(out, optimize=True)
    print(out, os.path.getsize(out), "bytes")

def ribbon(src, out):
    from PIL import ImageDraw
    size, ss = opt("size", 512), 4
    N = size * ss
    P = [np.array([float(v) for v in opt(k, d).split(",")]) * N for k, d in
         (("p0", "0.36,0.66"), ("p1", "0.10,0.20"), ("p2", "0.52,-0.02"), ("p3", "0.86,0.14"))]
    disc = Image.open(src).convert("RGBA")
    dw = opt("dw", 0.46) * N
    disc = disc.resize((int(dw), int(dw * disc.height / disc.width)), Image.LANCZOS)
    w0 = opt("w0", 0.5) * dw
    t = np.linspace(0, 1, 400)[:, None]
    B = (1 - t) ** 3 * P[0] + 3 * (1 - t) ** 2 * t * P[1] + 3 * (1 - t) * t ** 2 * P[2] + t ** 3 * P[3]
    dB = np.gradient(B, axis=0); nrm = np.stack([-dB[:, 1], dB[:, 0]], -1); nrm /= np.linalg.norm(nrm, axis=1, keepdims=True)
    tt = t[:, 0]
    tw = np.abs(np.cos(math.pi * opt("twist", 0.6) * tt)) * 0.85 + 0.15
    half = (w0 / 2) * (1 - tt) ** opt("taper", 1.2) * tw + ss * 0.8
    blue = np.array([64, 140, 255]); paper = np.array([247, 240, 219])
    layer = Image.new("RGBA", (N, N), (0, 0, 0, 0)); dr = ImageDraw.Draw(layer)
    for i in range(len(tt) - 1, 0, -1):
        a, b = B[i - 1], B[i]
        q = [tuple(a + nrm[i - 1] * half[i - 1]), tuple(b + nrm[i] * half[i]), tuple(b - nrm[i] * half[i]), tuple(a - nrm[i - 1] * half[i - 1])]
        f = opt("fade", 0.8) * tt[i] ** 1.4
        c = (blue * (1 - f) + paper * f).astype(int)
        al = int(255 * (1 - 0.6 * tt[i] ** 2))
        dr.polygon(q, fill=(int(c[0]), int(c[1]), int(c[2]), al))
    layer = layer.resize((size, size), Image.LANCZOS)
    d0 = P[0] / ss
    layer.alpha_composite(disc.resize((max(1, disc.width // ss), max(1, disc.height // ss)), Image.LANCZOS),
                          (int(d0[0] - disc.width / ss / 2), int(d0[1] - disc.height / ss / 2)))
    bb = layer.getchannel("A").point(lambda v: 255 if v > 2 else 0).getbbox()
    layer.crop((max(0, bb[0] - 2), max(0, bb[1] - 2), min(size, bb[2] + 2), min(size, bb[3] + 2))).save(out, optimize=True)
    print(out, os.path.getsize(out), "bytes")

def main():
    kind, src, out = sys.argv[1], sys.argv[2], sys.argv[3]
    if kind == "still":
        return still(src, out)
    if kind == "ribbon":
        return ribbon(src, out)
    tris, uvs, cols, tex, texl = load_car(src) if kind == "car" else load_hammer() if kind == "hammer" else load_mesh(src)
    size, ss = opt("size", 384), opt("ss", 4)
    R = rot(math.radians(opt("yaw", 0.0)), math.radians(opt("pitch", 0.0)), math.radians(opt("roll", 0.0)))
    c0 = (tris.reshape(-1, 3).min(0) + tris.reshape(-1, 3).max(0)) / 2
    W = (tris - c0) @ R.T
    az, el = math.radians(opt("azim", 60.0)), math.radians(opt("elev", 20.0))
    fwd = -np.array([math.cos(el) * math.cos(az), math.cos(el) * math.sin(az), math.sin(el)])
    right = np.cross(fwd, [0, 0, 1]); right /= np.linalg.norm(right)
    up = np.cross(right, fwd)
    rad = np.linalg.norm(W.reshape(-1, 3), axis=1).max()
    fov = math.radians(opt("fov", 18.0))
    dist = rad / math.sin(fov / 2)
    eye = -fwd * dist
    if opt("eye", ""):
        eye = np.array([float(v) for v in opt("eye", "").split(",")]) - c0
        fwd = np.array([float(v) for v in opt("look", "0,0,0").split(",")]) - c0 - eye
        dist = np.linalg.norm(fwd); fwd /= dist
        right = np.cross(fwd, [0, 0, 1]); right /= np.linalg.norm(right)
        up = np.cross(right, fwd)
    P = W - eye
    zc = P @ fwd; xc = P @ right; yc = P @ up
    f = 1 / math.tan(fov / 2)
    sx, sy = xc / zc * f, yc / zc * f
    pd = opt("prop", "")
    ring_xy = None
    if pd:
        cxp, czp, rp = [float(x) for x in pd.split(",")]
        ang = np.linspace(0, 2 * math.pi, 97)
        ring = np.stack([np.full_like(ang, cxp), rp * np.cos(ang), czp + rp * np.sin(ang)], -1)
        Dw = (ring - c0) @ R.T - eye
        dz = Dw @ fwd
        ring_xy = ((Dw @ right) / dz * f, (Dw @ up) / dz * f)
    ax_ = np.concatenate([sx.ravel()] + ([ring_xy[0]] if pd else []))
    ay_ = np.concatenate([sy.ravel()] + ([ring_xy[1]] if pd else []))
    lo_x, hi_x, lo_y, hi_y = ax_.min(), ax_.max(), ay_.min(), ay_.max()
    N = size * ss
    margin = opt("margin", 0.04)
    sc = (1 - 2 * margin) * N / max(hi_x - lo_x, hi_y - lo_y)
    px = (sx - (lo_x + hi_x) / 2) * sc + N / 2
    py = N / 2 - (sy - (lo_y + hi_y) / 2) * sc
    py += opt("dy", 0.0) * N
    nrm = np.cross(W[:, 1] - W[:, 0], W[:, 2] - W[:, 0])
    nl = np.linalg.norm(nrm, axis=1); keep = nl > 1e-12
    keep[DROP] = False
    nrm[keep] /= nl[keep, None]
    facing = (W.mean(1) - eye) @ fwd * 0 + (nrm @ fwd)
    nrm[facing > 0] *= -1
    vn = None
    if kind == "car" and opt("smooth", 0.0) > 0:
        X = tris[..., 0]
        x_lo, x_hi = X.min(), X.max()
        cen = X.mean(1)
        sm = keep & (cen >= x_hi - opt("smooth", 0.0) * (x_hi - x_lo))
        wp = os.path.join(src, "wheels.txt")
        if os.path.exists(wp):
            for ln in open(wp):
                wx, wy, wz, wr, whw, _f = [float(v) for v in ln.split()]
                Cw = np.array([wx, -wz, wy])
                q = tris - Cw
                sm &= ~((np.hypot(q[..., 0], q[..., 2]) <= wr * 1.12) & (np.abs(q[..., 1]) <= whw + 0.12)).all(1)
        area = np.linalg.norm(np.cross(W[:, 1] - W[:, 0], W[:, 2] - W[:, 0]), axis=1)
        ids = np.nonzero(sm)[0]
        key = np.round(W[ids].reshape(-1, 3) / 2e-4).astype(np.int64)
        _, inv = np.unique(key, axis=0, return_inverse=True)
        inv = inv.reshape(-1, 3)
        cs = math.cos(math.radians(opt("cangle_s", 40.0)))
        at = {}
        for j, t in enumerate(ids):
            for c in range(3):
                at.setdefault(inv[j, c], []).append(t)
        vn = {}
        for j, t in enumerate(ids):
            ns = []
            for c in range(3):
                acc = np.zeros(3)
                for u in at[inv[j, c]]:
                    if nrm[u] @ nrm[t] >= cs:
                        acc += nrm[u] * area[u]
                ln_ = np.linalg.norm(acc)
                ns.append(acc / ln_ if ln_ > 1e-12 else nrm[t])
            vn[t] = np.array(ns)
    L = np.array(opt("light", "0.35,0.55,0.75").split(","), float); L /= np.linalg.norm(L)
    col = np.zeros((N, N, 3), np.float32); dep = np.full((N, N), np.inf, np.float32)
    istex = np.zeros((N, N), bool)
    tid = np.full((N, N), -1, np.int32); nb = np.zeros((N, N, 3), np.float32)
    for t in np.nonzero(keep)[0]:
        x0, y0 = px[t], py[t]
        bx0, bx1 = int(max(0, math.floor(x0.min()))), int(min(N - 1, math.ceil(x0.max())))
        by0, by1 = int(max(0, math.floor(y0.min()))), int(min(N - 1, math.ceil(y0.max())))
        if bx1 < bx0 or by1 < by0: continue
        X, Y = np.meshgrid(np.arange(bx0, bx1 + 1) + 0.5, np.arange(by0, by1 + 1) + 0.5)
        (ax, bx_, cx), (ay, by_, cy) = x0, y0
        den = (by_ - cy) * (ax - cx) + (cx - bx_) * (ay - cy)
        if abs(den) < 1e-9: continue
        l0 = ((by_ - cy) * (X - cx) + (cx - bx_) * (Y - cy)) / den
        l1 = ((cy - ay) * (X - cx) + (ax - cx) * (Y - cy)) / den
        l2 = 1 - l0 - l1
        m = (l0 >= -1e-6) & (l1 >= -1e-6) & (l2 >= -1e-6)
        if not m.any(): continue
        iz = l0 / zc[t, 0] + l1 / zc[t, 1] + l2 / zc[t, 2]
        z = 1 / iz
        sub = dep[by0:by1 + 1, bx0:bx1 + 1]
        m &= z < sub
        if not m.any(): continue
        if tex[t] >= 0:
            w0, w1, w2 = l0 / zc[t, 0] * z, l1 / zc[t, 1] * z, l2 / zc[t, 2] * z
            u = w0 * uvs[t, 0, 0] + w1 * uvs[t, 1, 0] + w2 * uvs[t, 2, 0]
            v = w0 * uvs[t, 0, 1] + w1 * uvs[t, 1, 1] + w2 * uvs[t, 2, 1]
            T = texl[tex[t]]; th, tw = T.shape[:2]
            iu = (np.mod(u, 1.0) * tw).astype(int).clip(0, tw - 1)
            iv = (np.mod(v, 1.0) * th).astype(int).clip(0, th - 1)
            s = T[iv, iu]
            m &= s[..., 3] > 0.5
            if not m.any(): continue
            c = s[..., :3]
        else:
            c = np.broadcast_to(cols[t].mean(0), m.shape + (3,))
        sub[m] = z[m]
        col[by0:by1 + 1, bx0:bx1 + 1][m] = c[m]
        tid[by0:by1 + 1, bx0:bx1 + 1][m] = t
        istex[by0:by1 + 1, bx0:bx1 + 1][m] = tex[t] >= 0
        if vn is not None and t in vn:
            w0, w1, w2 = l0 / zc[t, 0] * z, l1 / zc[t, 1] * z, l2 / zc[t, 2] * z
            n3 = vn[t]
            ni = w0[..., None] * n3[0] + w1[..., None] * n3[1] + w2[..., None] * n3[2]
            ni /= np.maximum(np.linalg.norm(ni, axis=-1, keepdims=True), 1e-9)
            nb[by0:by1 + 1, bx0:bx1 + 1][m] = ni[m]
        else:
            nb[by0:by1 + 1, bx0:bx1 + 1][m] = nrm[t]
    mask = tid >= 0
    disc = np.zeros((N, N), bool)
    if pd:
        dxp, dyp = ring_xy
        qx = (dxp - (lo_x + hi_x) / 2) * sc + N / 2
        qy = N / 2 - (dyp - (lo_y + hi_y) / 2) * sc + opt("dy", 0.0) * N
        from PIL import ImageDraw
        im = Image.new("L", (N, N), 0)
        ImageDraw.Draw(im).polygon(list(zip(qx.tolist(), qy.tolist())), fill=255)
        disc = np.array(im) > 127
    sat = opt("sat", 0.45)
    g = opt("gamma", 1.0)
    chroma = col.max(-1, keepdims=True) - col.min(-1, keepdims=True)
    k = np.clip(chroma * opt("chromak", 8.0), 0, 1) if kind == "car" else 1.0
    col = col ** (1 - (1 - g) * k)
    lum = (col * [0.3, 0.59, 0.11]).sum(-1, keepdims=True)
    c = lum + (col - lum) * sat
    lam = np.clip((nb * L).sum(-1, keepdims=True), 0, 1)
    shade = opt("amb", 0.62) + (1 - opt("amb", 0.62)) * lam
    c = c * shade
    if opt("spec", 0.0) > 0:
        H = L - fwd; H /= np.linalg.norm(H)
        c = c + opt("spec", 0.0) * np.clip((nb * H).sum(-1, keepdims=True), 0, 1) ** opt("shin", 30.0) * mask[..., None]
    paper = np.array([0.97, 0.94, 0.86]) if opt("paper", 1) else np.ones(3)
    c = c * paper * opt("bright", 1.0)
    ink = np.array([0.17, 0.15, 0.13])
    c = np.maximum(c, ink * 0.9)
    lw = opt("line", 1.1) * ss
    d_out = ndimage.distance_transform_edt(~mask)
    d_in = ndimage.distance_transform_edt(mask)
    sil = np.clip(lw / 2 + 0.5 - np.where(mask, d_in, d_out), 0, 1)
    cw = opt("crease", 0.55) * ss
    edge = np.zeros_like(mask)
    zf = np.where(mask, dep, 1e9)
    for dy, dx in ((0, 1), (1, 0)):
        a_t, b_t = tid, np.roll(np.roll(tid, -dy, 0), -dx, 1)
        a_n, b_n = nb, np.roll(np.roll(nb, -dy, 0), -dx, 1)
        a_z, b_z = zf, np.roll(np.roll(zf, -dy, 0), -dx, 1)
        diff = (a_t != b_t) & (a_t >= 0) & (b_t >= 0)
        cosang = (a_n * b_n).sum(-1)
        jump = np.abs(a_z - b_z) > opt("zjump", 0.012) * dist
        e = diff & ((cosang < math.cos(math.radians(opt("cangle", 50.0)))) | jump)
        edge |= e
    d_e = ndimage.distance_transform_edt(~edge)
    crease = np.clip(cw / 2 + 0.5 - d_e, 0, 1) * mask * opt("cstrength", 0.75)
    inkc = np.maximum(sil, crease)[..., None]
    rgb = c * (1 - inkc) + ink * inkc
    alpha = np.clip(mask.astype(np.float32) + sil, 0, 1)
    if disc.any():
        da = opt("propa", 0.22)
        dd = ndimage.distance_transform_edt(disc)
        rim = np.clip(0.5 * ss + 0.5 - dd, 0, 1) * disc * 0.55
        wash = disc * da
        over = np.maximum(wash, rim)[..., None]
        oc = ink * 0.8 + 0.2 * np.array([0.5, 0.47, 0.4])
        a0 = alpha[..., None]
        na = a0 + over * (1 - a0)
        rgb = (rgb * a0 * (1 - over) + oc * over) / np.maximum(na, 1e-4)
        alpha = na[..., 0]
    if opt("shadow", 0) and kind == "car":
        ys, xs = np.nonzero(mask)
        cxs, bot = xs.mean(), ys.max()
        wid = (xs.max() - xs.min()) * 0.52
        hh = N * 0.035
        Y, X = np.mgrid[0:N, 0:N]
        e = ((X - cxs) / wid) ** 2 + ((Y - bot + hh * 0.6) / hh) ** 2
        sh = np.clip(1 - e, 0, 1) ** 0.7 * opt("shadowa", 0.35) * (~mask)
        rgb = np.where(mask[..., None] | (sil[..., None] > 0), rgb, ink)
        alpha = np.maximum(alpha, sh)
    pre = np.concatenate([rgb * alpha[..., None], alpha[..., None]], -1)
    pre = pre.reshape(size, ss, size, ss, 4).mean((1, 3))
    a = pre[..., 3:4]
    outp = np.where(a > 1e-4, pre[..., :3] / np.maximum(a, 1e-4), 0)
    img = np.concatenate([outp, a], -1)
    im8 = Image.fromarray((img.clip(0, 1) * 255 + 0.5).astype(np.uint8), "RGBA")
    if opt("tilt", 0.0):
        im8 = im8.rotate(opt("tilt", 0.0), resample=Image.BICUBIC, expand=True)
        size = max(im8.size)
    bb = im8.getchannel("A").point(lambda v: 255 if v > 2 else 0).getbbox()
    if DROP and not opt("tilt", 0.0):
        qx, qy = px[DROP].ravel() / ss, py[DROP].ravel() / ss
        bb = (min(bb[0], int(math.floor(qx.min()))), min(bb[1], int(math.floor(qy.min()))),
              max(bb[2], int(math.ceil(qx.max()))), max(bb[3], int(math.ceil(qy.max()))))
    pad = 2
    im8 = im8.crop((max(0, bb[0] - pad), max(0, bb[1] - pad), min(size, bb[2] + pad), min(size, bb[3] + pad)))
    im8.save(out, optimize=True)
    print(out, os.path.getsize(out), "bytes")

main()
