# SPDX-License-Identifier: MPL-2.0
# Copyright 2026 The Vancouver Ultimate Authors
#
# This Source Code Form is subject to the terms of the Mozilla Public
# License, v. 2.0. If a copy of the MPL was not distributed with this
# file, You can obtain one at https://mozilla.org/MPL/2.0/.

import math
import os

import numpy as np

import cmu_amc

VIDEO = os.path.expanduser(os.environ.get("VIDEO_POSE_DIR", "~/ultimate_re/video_pose"))
SMOOTH = 5
PICTURE_XY = True
I = {n: i for i, n in enumerate(
    ["nose", "l_eye_in", "l_eye", "l_eye_out", "r_eye_in", "r_eye", "r_eye_out", "l_ear", "r_ear", "mouth_l",
     "mouth_r", "l_shoulder", "r_shoulder", "l_elbow", "r_elbow", "l_wrist", "r_wrist", "l_pinky", "r_pinky",
     "l_index", "r_index", "l_thumb", "r_thumb", "l_hip", "r_hip", "l_knee", "r_knee", "l_ankle", "r_ankle",
     "l_heel", "r_heel", "l_foot", "r_foot"])}
LIMBS = [("lfemur", "root", "l_hip", "l_knee"), ("ltibia", "lfemur", "l_knee", "l_ankle"),
         ("lfoot", "ltibia", "l_heel", "l_foot"), ("rfemur", "root", "r_hip", "r_knee"),
         ("rtibia", "rfemur", "r_knee", "r_ankle"), ("rfoot", "rtibia", "r_heel", "r_foot"),
         ("lhumerus", "thorax", "l_shoulder", "l_elbow"), ("lradius", "lhumerus", "l_elbow", "l_wrist"),
         ("lwrist", "lradius", "l_wrist", "l_index"), ("rhumerus", "thorax", "r_shoulder", "r_elbow"),
         ("rradius", "rhumerus", "r_elbow", "r_wrist"), ("rwrist", "rradius", "r_wrist", "r_index")]


def _unit(v):
    n = np.linalg.norm(v)
    return v / n if n > 1e-9 else v


def _frame(left, up):
    y = _unit(up)
    x = _unit(left - y * np.dot(left, y))
    z = np.cross(x, y)
    return np.column_stack([x, y, z])


def _swing(a, b):
    a, b = _unit(a), _unit(b)
    v = np.cross(a, b)
    c = float(np.dot(a, b))
    if c < -0.9999:
        p = _unit(np.cross(a, [1.0, 0, 0] if abs(a[0]) < 0.9 else [0, 1.0, 0]))
        return 2 * np.outer(p, p) - np.eye(3)
    vx = np.array([[0, -v[2], v[1]], [v[2], 0, -v[0]], [-v[1], v[0], 0]])
    return np.eye(3) + vx + vx @ vx / (1.0 + c)


def _slerp(r0, r1, t):
    d = r0.T @ r1
    ang = math.acos(max(-1.0, min(1.0, (np.trace(d) - 1) / 2)))
    if ang < 1e-6:
        return r0
    ax = np.array([d[2, 1] - d[1, 2], d[0, 2] - d[2, 0], d[1, 0] - d[0, 1]]) / (2 * math.sin(ang))
    a = ang * t
    k = np.array([[0, -ax[2], ax[1]], [ax[2], 0, -ax[0]], [-ax[1], ax[0], 0]])
    return r0 @ (np.eye(3) + math.sin(a) * k + (1 - math.cos(a)) * k @ k)


def _smooth(p):
    out = p.copy()
    n = len(p)
    for f in range(n):
        if np.isnan(out[f]).any():
            prev = next((out[g] for g in range(f - 1, -1, -1) if not np.isnan(out[g]).any()), None)
            out[f] = prev if prev is not None else out[f]
    h = SMOOTH // 2
    sm = out.copy()
    for f in range(n):
        lo, hi = max(0, f - h), min(n, f + h + 1)
        sm[f] = np.nanmean(out[lo:hi], axis=0)
    return sm


def video_frames(spec, sk, fps_out=30):
    path, person, t0, t1 = spec.split(":")[:4]
    d = np.load(os.path.join(VIDEO, path))
    fps = float(d["fps"])
    w = d["world"][:, int(person)]
    a, b = int(float(t0) * fps), min(len(w), int(float(t1) * fps))
    w = w[a:b]
    if PICTURE_XY:
        im = d["image"][a:b, int(person), :, :2]
        hip_i = (im[:, I["l_hip"]] + im[:, I["r_hip"]]) / 2
        sh_i = (im[:, I["l_shoulder"]] + im[:, I["r_shoulder"]]) / 2
        hip_w = (w[:, I["l_hip"]] + w[:, I["r_hip"]]) / 2
        sh_w = (w[:, I["l_shoulder"]] + w[:, I["r_shoulder"]]) / 2
        k = np.nanmedian(np.linalg.norm(sh_w - hip_w, axis=1) / np.linalg.norm(sh_i - hip_i, axis=1))
        xy = (im - hip_i[:, None, :]) * k
        w = np.concatenate([xy, w[..., 2:3]], axis=-1)
    pts = _smooth(w)
    pts = np.stack([-pts[..., 0], -pts[..., 1], pts[..., 2]], axis=-1)
    legs_sk = (sk.bones["lfemur"]["length"] + sk.bones["ltibia"]["length"]) * cmu_amc.UNIT_M
    lv = np.nanmedian(np.linalg.norm(pts[:, I["l_hip"]] - pts[:, I["l_knee"]], axis=1)
                      + np.linalg.norm(pts[:, I["l_knee"]] - pts[:, I["l_ankle"]], axis=1))
    pts = pts * (legs_sk / lv)
    frames = []
    yaws = []
    for P in pts:
        g = {}
        hip_m = (P[I["l_hip"]] + P[I["r_hip"]]) / 2
        sh_m = (P[I["l_shoulder"]] + P[I["r_shoulder"]]) / 2
        up = sh_m - hip_m
        g["root"] = _frame(P[I["l_hip"]] - P[I["r_hip"]], up)
        g["thorax"] = _frame(P[I["l_shoulder"]] - P[I["r_shoulder"]], up)
        g["head"] = _frame(P[I["l_ear"]] - P[I["r_ear"]], up)
        g["lowerback"] = _slerp(g["root"], g["thorax"], 0.33)
        g["upperback"] = _slerp(g["root"], g["thorax"], 0.67)
        g["lowerneck"] = _slerp(g["thorax"], g["head"], 0.4)
        g["upperneck"] = _slerp(g["thorax"], g["head"], 0.8)
        for s in ("lhipjoint", "rhipjoint"):
            g[s] = g["root"]
        for s in ("lclavicle", "rclavicle"):
            g[s] = g["thorax"]
        for seg, par, p0, p1 in LIMBS:
            rest = g[par] @ sk.bones[seg]["direction"]
            g[seg] = _swing(rest, P[I[p1]] - P[I[p0]]) @ g[par]
        for s, par in (("ltoes", "lfoot"), ("rtoes", "rfoot"), ("lhand", "lwrist"), ("rhand", "rwrist"),
                       ("lfingers", "lwrist"), ("rfingers", "rwrist"), ("lthumb", "lwrist"), ("rthumb", "rwrist")):
            g[s] = g[par]
        for s in sk.order:
            g.setdefault(s, g["root"])
        f = g["root"] @ np.array([0, 0, 1.0])
        yaws.append(math.atan2(f[0], f[2]))
        low = min(P[I["l_foot"]][1], P[I["r_foot"]][1], P[I["l_heel"]][1], P[I["r_heel"]][1])
        frames.append((g, np.array([0.0, -low, 0.0]), 0.0))
    yaw = math.atan2(np.mean(np.sin(yaws)), np.mean(np.cos(yaws)))
    c, s_ = math.cos(-yaw), math.sin(-yaw)
    ry = np.array([[c, 0, s_], [0, 1, 0], [-s_, 0, c]])
    out = []
    step = fps / fps_out
    k = 0.0
    while int(k) < len(frames):
        g, hp, toes = frames[int(k)]
        out.append(({n: ry @ m for n, m in g.items()}, hp, toes))
        k += step
    return out
