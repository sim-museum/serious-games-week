#!/usr/bin/env python3
# SPDX-License-Identifier: MPL-2.0
# This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
# distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
import sys, math, os
import numpy as np
from PIL import Image
from numba import njit, prange


def opt(name, d):
    for a in reversed(sys.argv[2:]):
        if a.startswith(name + "="):
            v = a.split("=", 1)[1]
            return v if isinstance(d, str) else type(d)(v)
    return d

R_OUT = 136.5
DEPTH = 32.0
TH = 2.1
DOME = 2.2
R_PLATE = 100.0
Z_SH = -12.6
LIP_R = 2.5


def outer_curve(step=0.02):
    pts, tag = [], []
    ztop = lambda r: -DOME * (r / R_PLATE) ** 2
    n = int(R_PLATE / step)
    for i in range(n):
        r = R_PLATE * i / n
        pts.append((r, ztop(r)))
        tag.append(0)
    r0, z0 = R_PLATE, ztop(R_PLATE)
    a, b = R_OUT - r0, z0 - Z_SH
    m = 220
    for i in range(m):
        t = (i / m) * math.pi / 2
        c, s = math.cos(t), math.sin(t)
        p = 2.4
        x = abs(s) ** (2 / p)
        y = abs(c) ** (2 / p)
        pts.append((r0 + a * x, Z_SH + b * y))
        tag.append(1)
    z_lip = -DEPTH + LIP_R
    n = 200
    for i in range(n + 1):
        u = i / n
        z = Z_SH + (z_lip - Z_SH) * u
        r = R_OUT + 0.5 * math.sin(math.pi * u) ** 2 - 1.0 * u ** 3
        pts.append((r, z))
        tag.append(2)
    P = np.array(pts, np.float64)
    return P, np.array(tag)


def resample(P, step):
    d = np.hypot(*np.diff(P, axis=0).T)
    s = np.concatenate([[0], np.cumsum(d)])
    keep = s[-1] / step
    u = np.linspace(0, s[-1], int(keep) + 2)
    return np.stack([np.interp(u, s, P[:, 0]), np.interp(u, s, P[:, 1])], -1), u


def normals(P):
    T = np.gradient(P, axis=0)
    T /= np.linalg.norm(T, axis=1, keepdims=True)
    return T, np.stack([-T[:, 1], T[:, 0]], -1)


def profile():
    O, tag = outer_curve()
    O, _ = resample(O, 0.02)
    T, N = normals(O)
    I = O - N * TH
    A = O[-1]
    C = (A[0] - LIP_R, A[1])
    lip = []
    n = 400
    for i in range(1, n + 1):
        t = math.radians(-180 * i / n)
        lip.append((C[0] + LIP_R * math.cos(t), C[1] + LIP_R * math.sin(t)))
    B = np.array(lip[-1])
    Irev = I[::-1]
    zend = A[1] + 8.0
    k = int(np.argmax(Irev[:, 1] > zend))
    blend = []
    m = 300
    for i in range(1, m):
        u = i / m
        w = 0.5 - 0.5 * math.cos(math.pi * u)
        z = B[1] + (Irev[k, 1] - B[1]) * u
        r_wall = np.interp(z, Irev[:k + 1, 1], Irev[:k + 1, 0])
        r = B[0] + (r_wall - B[0]) * w
        blend.append((r, z))
    inner = Irev[k:]
    P = np.concatenate([O, np.array(lip), np.array(blend), inner])
    P, s = resample(P, 0.02)
    T, N = normals(P)
    nO = len(resample(O, 0.02)[0])
    top = np.zeros(len(P), bool)
    top[:nO] = True
    under = np.zeros(len(P), bool)
    under[nO:] = True
    disp = np.zeros(len(P))
    r_ = P[:, 0]
    rings = opt("rings", 8)
    for k in range(rings):
        rr = 104.5 + 2.6 * k
        disp += np.where(top & (P[:, 1] > Z_SH + 1), 0.28 * np.exp(-((r_ - rr) / 0.42) ** 2), 0)
    disp += np.where(top, -0.55 * np.exp(-((r_ - (R_PLATE - 1.5)) / 1.4) ** 2), 0)
    disp += np.where(top & (P[:, 1] < -DEPTH + LIP_R + 1.5), 0.08 * np.exp(-((P[:, 1] - (-DEPTH + LIP_R + 0.6)) / 0.18) ** 2), 0)
    Q = P + N * disp[:, None]
    g = np.abs(np.gradient(disp, s))
    fine = (np.abs(disp) > 0.003) | (g > 0.003)
    fine = np.convolve(fine.astype(float), np.ones(151), "same") > 0
    keep, acc = [0], 0.0
    ang0 = math.atan2(T[0, 1], T[0, 0])
    for i in range(1, len(Q)):
        acc += s[i] - s[i - 1]
        ang = abs(math.atan2(T[i, 1], T[i, 0]) - ang0)
        ang = min(ang, 2 * math.pi - ang)
        if acc >= (0.1 if fine[i] else 0.4) or ang > math.radians(3):
            keep.append(i)
            acc = 0.0
            ang0 = math.atan2(T[i, 1], T[i, 0])
    if keep[-1] != len(Q) - 1:
        keep.append(len(Q) - 1)
    Qk = Q[keep]
    dq = np.gradient(Qk, axis=0)
    dq /= np.linalg.norm(dq, axis=1, keepdims=True)
    NQ = np.stack([-dq[:, 1], dq[:, 0]], -1)
    side = np.where(top[keep], 0, 1).astype(np.int64)
    return Qk / 1000.0, NQ, side


@njit(cache=False)
def hash01(a, b, c):
    h = (a * 0x9E3779B1) ^ (b * 0x85EBCA77) ^ (c * 0xC2B2AE3D)
    h &= 0xFFFFFFFF
    h ^= h >> 16
    h = (h * 0x7FEB352D) & 0xFFFFFFFF
    h ^= h >> 15
    h = (h * 0x846CA68B) & 0xFFFFFFFF
    h ^= h >> 16
    return (h & 0xFFFFFF) / 16777216.0


@njit(cache=False)
def env(dx, dy, dz, sk, tint):
    if dz >= 0:
        h = 1 - dz
        r, g_, b = 0.55 * sk + 0.45 * sk * h * h, 0.70 * sk + 0.30 * sk * h * h, 0.95 * sk + 0.05 * sk * h * h
    else:
        g = 0.36 * sk
        r, g_, b = 0.55 * g, 0.80 * g, 0.40 * g
    y = 0.3 * r + 0.59 * g_ + 0.11 * b
    return y + (r - y) * tint, y + (g_ - y) * tint, y + (b - y) * tint


@njit(cache=False)
def backdrop(dx, dy, dz, hz):
    dz = dz + hz
    if dz >= 0:
        h = (1 - dz) ** 6
        return 0.06 + 0.40 * h, 0.20 + 0.42 * h, 0.62 + 0.28 * h
    g = min(1.0, -dz * 4)
    haze = max(0.0, 1 - -dz * 30)
    return 0.16 - 0.08 * g + 0.14 * haze, 0.36 - 0.14 * g + 0.12 * haze, 0.10 - 0.05 * g + 0.16 * haze


@njit(cache=False)
def emblem(x, y):
    rho = math.sqrt(x * x + y * y)
    phi = math.atan2(y, x)
    v = 0.0
    e = 0.35
    if 17.0 - e < rho < 19.5 + e:
        v = max(v, min(1.0, min(rho - 17.0 + e, 19.5 + e - rho) / (2 * e)))
    c = 0.5 + 0.5 * math.cos(7 * phi)
    rs = 6.0 + 8.0 * c ** 3
    if rho < rs + e:
        v = max(v, min(1.0, (rs + e - rho) / (2 * e)))
    if rho < 3.0 + e:
        v = min(v, max(0.0, (rho - 3.0 + e) / (2 * e)))
    return v


@njit(cache=False)
def intersect(ox, oy, oz, dx, dy, dz, PR, PZ, tmax):
    best_t = tmax
    best_i = -1
    best_s = 0.0
    a2 = dx * dx + dy * dy
    b2 = ox * dx + oy * dy
    c2 = ox * ox + oy * oy
    n = len(PR) - 1
    for c0 in range(0, n, CHUNK):
        c1 = min(c0 + CHUNK, n)
        zlo, zhi, rlo, rhi = 1e9, -1e9, 1e9, -1e9
        for j in range(c0, c1 + 1):
            zlo = min(zlo, PZ[j])
            zhi = max(zhi, PZ[j])
            rlo = min(rlo, PR[j])
            rhi = max(rhi, PR[j])
        zlo -= 1e-7
        zhi += 1e-7
        if abs(dz) < 1e-12:
            if oz < zlo or oz > zhi:
                continue
            t0, t1 = 1e-7, best_t
        else:
            ta_ = (zlo - oz) / dz
            tb_ = (zhi - oz) / dz
            t0, t1 = max(min(ta_, tb_), 1e-7), min(max(ta_, tb_), best_t)
        if t0 > t1:
            continue
        tv = -b2 / a2 if a2 > 1e-15 else t0
        tv = min(max(tv, t0), t1)
        rmin2 = a2 * tv * tv + 2 * b2 * tv + c2
        rmax2 = max(a2 * t0 * t0 + 2 * b2 * t0 + c2, a2 * t1 * t1 + 2 * b2 * t1 + c2)
        if rmin2 > (rhi + 1e-7) ** 2 or rmax2 < max(rlo - 1e-7, 0.0) ** 2:
            continue
        for i in range(c0, c1):
            hit_t, hit_s = cone(ox, oy, oz, dx, dy, dz, PR, PZ, i, a2, b2, c2, best_t)
            if hit_t > 0:
                best_t, best_i, best_s = hit_t, i, hit_s
    return best_t, best_i, best_s


CHUNK = 12


@njit(cache=False)
def cone(ox, oy, oz, dx, dy, dz, PR, PZ, i, a2, b2, c2, best_t):
    if True:
        r0, z0, r1, z1 = PR[i], PZ[i], PR[i + 1], PZ[i + 1]
        dzs = z1 - z0
        if abs(dzs) < 1e-12:
            if abs(dz) < 1e-15:
                return -1.0, 0.0
            t = (z0 - oz) / dz
            if t <= 1e-7 or t >= best_t:
                return -1.0, 0.0
            x = ox + t * dx
            y = oy + t * dy
            r = math.sqrt(x * x + y * y)
            lo, hi = min(r0, r1), max(r0, r1)
            if r < lo or r > hi or hi - lo < 1e-15:
                return -1.0, 0.0
            return t, (r - r0) / (r1 - r0)
        b = (r1 - r0) / dzs
        a = r0 - b * z0
        k0 = a + b * oz
        k1 = b * dz
        A = a2 - k1 * k1
        B = 2 * (b2 - k0 * k1)
        C = c2 - k0 * k0
        if abs(A) < 1e-14:
            if abs(B) < 1e-14:
                return -1.0, 0.0
            ta = -C / B
            tb = -1.0
        else:
            disc = B * B - 4 * A * C
            if disc < 0:
                return -1.0, 0.0
            sq = math.sqrt(disc)
            ta = (-B - sq) / (2 * A)
            tb = (-B + sq) / (2 * A)
            if ta > tb:
                ta, tb = tb, ta
        for t in (ta, tb):
            if t <= 1e-7 or t >= best_t:
                continue
            z = oz + t * dz
            s = (z - z0) / dzs
            if s < 0.0 or s > 1.0:
                continue
            if a + b * z < 0:
                continue
            return t, s
    return -1.0, 0.0


@njit(cache=False)
def to_local(M, x, y, z):
    return (M[0, 0] * x + M[1, 0] * y + M[2, 0] * z, M[0, 1] * x + M[1, 1] * y + M[2, 1] * z,
            M[0, 2] * x + M[1, 2] * y + M[2, 2] * z)


@njit(cache=False)
def to_world(M, x, y, z):
    return (M[0, 0] * x + M[0, 1] * y + M[0, 2] * z, M[1, 0] * x + M[1, 1] * y + M[1, 2] * z,
            M[2, 0] * x + M[2, 1] * y + M[2, 2] * z)


@njit(parallel=True, cache=False)
def render(N, spp, cam, M, NR, NZ, PR, PZ, SIDE, albedo, ink, L, sun, sk, trans, rough, exposure, bg, horizon, tint):
    ex, ey, ez = cam[0], cam[1], cam[2]
    fx, fy, fz = cam[3], cam[4], cam[5]
    rx_, ry_, rz_ = cam[6], cam[7], cam[8]
    ux, uy, uz = cam[9], cam[10], cam[11]
    f = cam[12]
    out = np.zeros((N, N, 5))
    lex, ley, lez = to_local(M, ex, ey, ez)
    for py in prange(N):
        for px in range(N):
            acc_r = 0.0
            acc_g = 0.0
            acc_b = 0.0
            acc_a = 0.0
            acc_d = 0.0
            pid = py * N + px
            for k in range(spp):
                jx = hash01(pid, k, 1)
                jy = hash01(pid, k, 2)
                sx = ((px + jx) / N * 2 - 1)
                sy = (1 - (py + jy) / N * 2)
                dx = fx * f + rx_ * sx + ux * sy
                dy = fy * f + ry_ * sx + uy * sy
                dz = fz * f + rz_ * sx + uz * sy
                nn = math.sqrt(dx * dx + dy * dy + dz * dz)
                dx /= nn
                dy /= nn
                dz /= nn
                ldx, ldy, ldz = to_local(M, dx, dy, dz)
                t, i, s = intersect(lex, ley, lez, ldx, ldy, ldz, PR, PZ, 1e9)
                if i < 0:
                    if bg:
                        br, bgc, bb_ = backdrop(dx, dy, dz, horizon)
                        acc_r += br
                        acc_g += bgc
                        acc_b += bb_
                        acc_a += 1.0
                    continue
                acc_d += 1.0
                hx, hy, hz = lex + t * ldx, ley + t * ldy, lez + t * ldz
                rh = math.sqrt(hx * hx + hy * hy)
                nr = NR[i] * (1 - s) + NR[i + 1] * s
                nz = NZ[i] * (1 - s) + NZ[i + 1] * s
                if rh > 1e-9:
                    nx, ny = nr * hx / rh, nr * hy / rh
                else:
                    nx, ny = 0.0, 0.0
                ln = math.sqrt(nx * nx + ny * ny + nz * nz)
                nx /= ln
                ny /= ln
                nz /= ln
                cr, cg, cb = albedo[0], albedo[1], albedo[2]
                rmm = rh * 1000.0
                if rmm < 21.0 and SIDE[i] == 0:
                    em = emblem(hx * 1000.0, hy * 1000.0)
                    cr = cr * (1 - em) + ink[0] * em
                    cg = cg * (1 - em) + ink[1] * em
                    cb = cb * (1 - em) + ink[2] * em
                wx, wy, wz = to_world(M, hx, hy, hz)
                wnx, wny, wnz = to_world(M, nx, ny, nz)
                vx, vy, vz = -dx, -dy, -dz
                ndv = wnx * vx + wny * vy + wnz * vz
                if ndv < 0:
                    wnx, wny, wnz = wnx - 1.02 * ndv * vx, wny - 1.02 * ndv * vy, wnz - 1.02 * ndv * vz
                    ln = math.sqrt(wnx * wnx + wny * wny + wnz * wnz)
                    wnx /= ln
                    wny /= ln
                    wnz /= ln
                    ndv = max(wnx * vx + wny * vy + wnz * vz, 1e-4)
                lnx, lny, lnz = to_local(M, wnx, wny, wnz)
                eps = 2e-5
                ox_, oy_, oz_ = hx + lnx * eps, hy + lny * eps, hz + lnz * eps
                u1 = hash01(pid, k, 3)
                u2 = hash01(pid, k, 4)
                if abs(wnz) < 0.9:
                    tx, ty, tz = -wny, wnx, 0.0
                else:
                    tx, ty, tz = 0.0, -wnz, wny
                tl = math.sqrt(tx * tx + ty * ty + tz * tz)
                tx /= tl
                ty /= tl
                tz /= tl
                bx, by, bz = wny * tz - wnz * ty, wnz * tx - wnx * tz, wnx * ty - wny * tx
                rr = math.sqrt(u1)
                th = 2 * math.pi * u2
                a1, a2_, a3 = rr * math.cos(th), rr * math.sin(th), math.sqrt(max(0.0, 1 - u1))
                sdx, sdy, sdz = tx * a1 + bx * a2_ + wnx * a3, ty * a1 + by * a2_ + wny * a3, tz * a1 + bz * a2_ + wnz * a3
                q1, q2, q3 = to_local(M, sdx, sdy, sdz)
                st, si, ss_ = intersect(ox_, oy_, oz_, q1, q2, q3, PR, PZ, 1e9)
                if si >= 0:
                    ar, ag, ab = 0.25 * albedo[0] * sk, 0.25 * albedo[1] * sk, 0.25 * albedo[2] * sk
                    ar += 0.15 * sk
                    ag += 0.15 * sk
                    ab += 0.15 * sk
                else:
                    ar, ag, ab = env(sdx, sdy, sdz, sk, tint)
                ndl = wnx * L[0] + wny * L[1] + wnz * L[2]
                sunv = 0.0
                if ndl > 0:
                    j1 = hash01(pid, k, 5) - 0.5
                    j2 = hash01(pid, k, 6) - 0.5
                    lx2, ly2, lz2 = L[0] + 0.03 * j1, L[1] + 0.03 * j2, L[2]
                    ll = math.sqrt(lx2 * lx2 + ly2 * ly2 + lz2 * lz2)
                    q1, q2, q3 = to_local(M, lx2 / ll, ly2 / ll, lz2 / ll)
                    st, si, ss_ = intersect(ox_, oy_, oz_, q1, q2, q3, PR, PZ, 1e9)
                    if si < 0:
                        sunv = ndl * sun
                tr = 0.0
                if ndl < 0 and trans > 0:
                    tr = -ndl * sun * trans
                kd_r = ar + sunv + tr * albedo[0] * 1.6
                kd_g = ag + sunv + tr * albedo[1] * 1.6
                kd_b = ab + sunv + tr * albedo[2] * 1.6
                hxv, hyv, hzv = L[0] + vx, L[1] + vy, L[2] + vz
                hl = math.sqrt(hxv * hxv + hyv * hyv + hzv * hzv)
                ndh = max((wnx * hxv + wny * hyv + wnz * hzv) / hl, 0.0)
                a2r = rough * rough * rough * rough
                dd = ndh * ndh * (a2r - 1) + 1
                D = a2r / (math.pi * dd * dd)
                F0 = 0.045
                vdh = max((vx * hxv + vy * hyv + vz * hzv) / hl, 0.0)
                Fh = F0 + (1 - F0) * (1 - vdh) ** 5
                spec = 0.0
                if sunv > 0:
                    spec = D * Fh / (4 * max(ndv, 0.15)) * sunv
                g1 = hash01(pid, k, 7)
                g2 = hash01(pid, k, 8)
                g3 = hash01(pid, k, 9)
                jn = rough * rough * 1.2
                mx, my, mz = wnx + jn * (g1 - 0.5), wny + jn * (g2 - 0.5), wnz + jn * (g3 - 0.5)
                ml = math.sqrt(mx * mx + my * my + mz * mz)
                mx /= ml
                my /= ml
                mz /= ml
                vdm = vx * mx + vy * my + vz * mz
                Rx, Ry, Rz = 2 * vdm * mx - vx, 2 * vdm * my - vy, 2 * vdm * mz - vz
                Fv = F0 + (1 - F0) * (1 - max(ndv, 0.0)) ** 5
                er, eg, eb = env(Rx, Ry, Rz, sk, tint)
                q1, q2, q3 = to_local(M, Rx, Ry, Rz)
                rt, ri, rs = intersect(ox_, oy_, oz_, q1, q2, q3, PR, PZ, 1e9)
                if ri >= 0:
                    er, eg, eb = 0.3 * albedo[0] * sk + 0.05, 0.3 * albedo[1] * sk + 0.05, 0.3 * albedo[2] * sk + 0.05
                kd = 1 - Fv
                acc_r += (cr * kd_r * kd + spec + er * Fv) * exposure
                acc_g += (cg * kd_g * kd + spec + eg * Fv) * exposure
                acc_b += (cb * kd_b * kd + spec + eb * Fv) * exposure
                acc_a += 1.0
            out[py, px, 0] = acc_r / spp
            out[py, px, 1] = acc_g / spp
            out[py, px, 2] = acc_b / spp
            out[py, px, 3] = acc_a / spp
            out[py, px, 4] = acc_d / spp
    return out


def rot(axis, deg):
    c, s = math.cos(math.radians(deg)), math.sin(math.radians(deg))
    if axis == "x":
        return np.array([[1, 0, 0], [0, c, -s], [0, s, c]])
    if axis == "y":
        return np.array([[c, 0, s], [0, 1, 0], [-s, 0, c]])
    return np.array([[c, -s, 0], [s, c, 0], [0, 0, 1]])


def main():
    outp = sys.argv[1]
    Q, NQ, side = profile()
    if opt("dump", 0):
        np.savetxt(outp, np.column_stack([Q * 1000, side]), fmt="%.4f", delimiter=",", header="r_mm,z_mm,underside")
        print("section: %d points" % len(Q))
        return
    size, ss, spp = opt("size", 680), opt("ss", 4), opt("spp", 32)
    N = size * ss
    print("section: %d points, %d cones" % (len(Q), len(Q) - 1), file=sys.stderr)
    PR, PZ = np.ascontiguousarray(Q[:, 0]), np.ascontiguousarray(Q[:, 1] + DEPTH / 2000)
    NR, NZ = np.ascontiguousarray(NQ[:, 0]), np.ascontiguousarray(NQ[:, 1])
    M = rot("x", -opt("roll", 32.0)) @ rot("y", opt("open", 158.0)) @ rot("z", opt("spin", 20.0))
    el = math.radians(opt("elev", 4.0))
    fov = math.radians(opt("fov", 30.0))
    f = 1 / math.tan(fov / 2)
    R = R_OUT / 1000
    dist = R * opt("room", 1.12 if opt("bg", 0) else 1.38) / math.sin(fov / 2)
    eye = np.array([-math.cos(el), 0.0, math.sin(el)]) * dist
    fwd = -eye / np.linalg.norm(eye)
    right = np.cross(fwd, [0, 0, 1.0])
    right /= np.linalg.norm(right)
    up = np.cross(right, fwd)
    cam = np.concatenate([eye, fwd, right, up, [f]]).astype(np.float64)
    L = np.array([float(v) for v in opt("sun", "-0.2,-0.6,0.75").split(",")])
    L /= np.linalg.norm(L)
    albedo = np.array([float(v) for v in opt("colour", "0.80,0.80,0.77").split(",")])
    ink = np.array([float(v) for v in opt("ink", "0.08,0.25,0.62").split(",")])
    bg = opt("bg", 0)
    img = render(N, spp, cam, np.ascontiguousarray(M), NR, NZ, PR, PZ, side, albedo, ink, L, opt("sunk", 1.6),
                 opt("sky", 0.85), opt("trans", 0.35), opt("rough", 0.22), opt("exposure", 1.05), bg,
                 math.sin(math.radians(opt("horizon", 14.0))), opt("tint", 1.0 if bg else 0.3))
    pre = img.reshape(size, ss, size, ss, 5).mean((1, 3))
    a = pre[..., 3:4]
    rgb = np.where(a > 1e-6, pre[..., :3] / np.maximum(a, 1e-6), 0)
    rgb = np.maximum(rgb, 0)
    rgb = rgb * (1 + rgb / 4) / (1 + rgb)
    rgb = np.where(rgb <= 0.0031308, 12.92 * rgb, 1.055 * np.power(np.maximum(rgb, 0), 1 / 2.4) - 0.055)
    o = np.concatenate([rgb.clip(0, 1), a.clip(0, 1)], -1)
    im = Image.fromarray((o * 255 + 0.5).astype(np.uint8), "RGBA")
    disc = Image.fromarray((pre[..., 4].clip(0, 1) * 255 + 0.5).astype(np.uint8), "L")
    bb = disc.point(lambda v: 255 if v > 2 else 0).getbbox()
    if bg:
        m = opt("margin", 0.09)
        mx, my = round((bb[2] - bb[0]) * m), round((bb[3] - bb[1]) * m)
        im = im.crop((max(0, bb[0] - mx), max(0, bb[1] - my), min(size, bb[2] + mx), min(size, bb[3] + my)))
        k = 4
        mask = Image.new("L", (im.width * k, im.height * k), 0)
        from PIL import ImageDraw
        ImageDraw.Draw(mask).rounded_rectangle((0, 0, im.width * k - 1, im.height * k - 1), round(min(im.size) * 0.07 * k), fill=255)
        im.putalpha(mask.resize(im.size, Image.LANCZOS))
    else:
        from scipy import ndimage
        A = np.asarray(im, np.float32) / 255.0
        a0 = A[..., 3]
        hgt = bb[3] - bb[1]
        if opt("edge", 0.22) > 0:
            inner = ndimage.gaussian_filter(ndimage.grey_erosion(a0, size=(3, 3)), 0.7)
            band = np.clip(a0 - inner, 0, 1)
            A[..., :3] *= (1 - opt("edge", 0.22) * band)[..., None]
        sh = np.zeros_like(a0)
        if opt("shadow", 0.30) > 0:
            dy, dxs = round(opt("drop", 0.16) * hgt), round(0.03 * hgt)
            sh = np.roll(np.roll(a0, dy, 0), dxs, 1)
            sh = ndimage.gaussian_filter(sh, opt("soft", 0.05) * hgt) * opt("shadow", 0.30)
        sc = np.array([0.30, 0.27, 0.23], np.float32)
        out_a = a0 + sh * (1 - a0)
        out_rgb = (A[..., :3] * a0[..., None] + sc * (sh * (1 - a0))[..., None]) / np.maximum(out_a, 1e-6)[..., None]
        im = Image.fromarray((np.concatenate([out_rgb, out_a[..., None]], -1).clip(0, 1) * 255 + 0.5).astype(np.uint8), "RGBA")
        bb = im.getchannel("A").point(lambda v: 255 if v > 2 else 0).getbbox()
        m = round(opt("margin", 3.0))
        im = im.crop((max(0, bb[0] - m), max(0, bb[1] - m), min(size, bb[2] + m), min(size, bb[3] + m)))
    im.save(outp, optimize=True)
    print(outp, im.size, os.path.getsize(outp), "bytes")


main()
