# SPDX-License-Identifier: MPL-2.0
# Copyright 2026 The Vancouver Ultimate Authors
#
# This Source Code Form is subject to the terms of the Mozilla Public
# License, v. 2.0. If a copy of the MPL was not distributed with this
# file, You can obtain one at https://mozilla.org/MPL/2.0/.

import math

from mathutils import Matrix, Vector

FPS = 30

ARM = {"r": ("RightArm", "RightForeArm", "RightHand"), "l": ("LeftArm", "LeftForeArm", "LeftHand")}
LEG = {"r": ("RightUpLeg", "RightLeg", "RightFoot"), "l": ("LeftUpLeg", "LeftLeg", "LeftFoot")}
SPINE = ("LowerBack", "Spine", "Spine1")

FOREHAND = {
    "release": 0.30,
    "keys": [
        (0.00, {"rhand": (0.28, 0.18, 0.95), "relbow": (0.6, -0.6, -0.6)}),
        (0.18, {"hips": {"drop": 0.09, "shift": (0.16, 0.0), "yaw": 22.0, "lean": 8.0},
                "spine": {"twist": 18.0, "bend": 8.0, "side": 8.0},
                "rfoot": (0.62, 0.12, None), "rhand": (0.55, -0.22, 0.88), "relbow": (0.3, -1.0, -0.4),
                "lhand": (-0.45, 0.02, 1.02), "lelbow": (-1.0, -0.2, -0.3)}),
        (0.30, {"hips": {"drop": 0.11, "shift": (0.20, 0.05), "yaw": 4.0, "lean": 10.0},
                "spine": {"twist": -4.0, "bend": 10.0, "side": 12.0},
                "rhand": (0.60, 0.45, 0.92), "relbow": (0.2, -0.3, -1.0)}),
        (0.45, {"hips": {"drop": 0.09, "shift": (0.18, 0.08), "yaw": -6.0, "lean": 9.0},
                "spine": {"twist": -16.0, "bend": 9.0, "side": 8.0},
                "rhand": (0.36, 0.72, 1.02), "relbow": (0.5, 0.2, -1.0)}),
        (1.00, {"hips": {"drop": 0.0, "shift": (0.0, 0.0), "yaw": 0.0, "lean": 0.0},
                "spine": {"twist": 0.0, "bend": 0.0, "side": 0.0},
                "rfoot": "idle", "rhand": (0.28, 0.20, 0.98), "relbow": (0.6, -0.6, -0.6),
                "lhand": "idle", "lelbow": None}),
    ],
}

_PALM_HANG = (-1.0, 0.0, -0.25)
HAMMER = {
    "release": 0.45,
    "keys": [
        (0.00, {"rhand": (0.28, 0.18, 0.95), "relbow": (0.6, -0.6, -0.6), "rpalm": _PALM_HANG}),
        (0.13, {"hips": {"drop": 0.04, "shift": (0.0, 0.0), "yaw": 14.0, "lean": 0.0},
                "spine": {"twist": 14.0, "bend": 0.0, "side": -4.0},
                "lfoot": (-0.17, 0.22, None),
                "rhand": (0.58, 0.02, 1.45), "relbow": (0.6, -0.5, -0.6), "rpalm": (-0.1, 0.9, -0.4),
                "lhand": (-0.30, 0.35, 1.15), "lelbow": (-1.0, 0.0, -0.3)}),
        (0.22, {"hips": {"drop": 0.06, "yaw": 20.0, "lean": -2.0},
                "spine": {"twist": 22.0, "bend": -4.0, "side": -6.0},
                "lfoot": (-0.16, 0.36, None),
                "rhand": (0.38, -0.08, 1.78), "relbow": (0.8, 0.5, 0.3), "rpalm": (-0.6, 0.7, 0.0),
                "lhand": (-0.22, 0.52, 1.32)}),
        (0.30, {"hips": {"drop": 0.08, "shift": (0.0, 0.02), "yaw": 22.0, "lean": -4.0},
                "spine": {"twist": 26.0, "bend": -8.0, "side": -8.0},
                "lfoot": (-0.16, 0.42, None),
                "rhand": (0.10, -0.20, 1.72), "relbow": (0.2, 0.35, 1.0), "rpalm": (-0.9, 0.2, 0.3),
                "lhand": (-0.18, 0.62, 1.40), "lelbow": (-1.0, 0.0, -0.2)}),
        (0.37, {"hips": {"yaw": 12.0, "lean": 0.0, "shift": (0.0, 0.06)},
                "spine": {"twist": 12.0, "bend": -2.0, "side": -6.0},
                "rhand": (0.14, -0.06, 1.84), "relbow": (0.1, 0.7, 0.8), "rpalm": (-0.9, 0.35, 0.2)}),
        (0.45, {"hips": {"drop": 0.08, "shift": (0.0, 0.12), "yaw": 0.0, "lean": 8.0},
                "spine": {"twist": -6.0, "bend": 10.0, "side": -2.0},
                "rhand": (0.20, 0.52, 1.90), "relbow": (1.0, 0.0, 0.6), "rpalm": (-0.5, 0.8, -0.2),
                "lhand": (-0.28, 0.25, 1.05)}),
        (0.62, {"hips": {"drop": 0.10, "shift": (0.0, 0.16), "yaw": -8.0, "lean": 14.0},
                "spine": {"twist": -16.0, "bend": 22.0, "side": 2.0},
                "rhand": (0.18, 0.80, 1.40), "relbow": (0.5, -0.3, -0.8), "rpalm": (-0.4, 0.3, -0.85)}),
        (0.85, {"hips": {"drop": 0.08, "shift": (0.0, 0.14), "yaw": -10.0, "lean": 12.0},
                "spine": {"twist": -18.0, "bend": 20.0, "side": 2.0},
                "rhand": (-0.06, 0.52, 1.05), "relbow": (1.0, -0.2, -0.6), "rpalm": (-0.6, -0.6, -0.4)}),
        (1.35, {"hips": {"drop": 0.0, "shift": (0.0, 0.0), "yaw": 0.0, "lean": 0.0},
                "spine": {"twist": 0.0, "bend": 0.0, "side": 0.0},
                "lfoot": "idle", "rhand": (0.28, 0.20, 0.98), "relbow": (0.6, -0.6, -0.6), "rpalm": _PALM_HANG,
                "lhand": "idle", "lelbow": None}),
    ],
    "through": (0.37, 0.45),
    "hinge_arms": True,
}

SCOOBER = {
    "release": 0.40,
    "keys": [
        (0.00, {"rhand": (0.28, 0.18, 0.95), "relbow": (0.6, -0.6, -0.6), "rpalm": _PALM_HANG}),
        (0.08, {"hips": {"drop": 0.04, "shift": (0.04, 0.0), "yaw": 8.0, "lean": 4.0},
                "spine": {"twist": 6.0, "bend": 4.0, "side": 4.0},
                "lfoot": (-0.16, 0.18, None),
                "rhand": (0.40, 0.10, 0.88), "relbow": (0.6, -0.6, -0.5), "rpalm": (-0.6, -0.2, 0.75),
                "lhand": (-0.30, 0.20, 1.00), "lelbow": (-1.0, -0.2, -0.4)}),
        (0.20, {"hips": {"drop": 0.05, "shift": (0.02, 0.06), "yaw": 4.0, "lean": 2.0},
                "spine": {"twist": 2.0, "bend": 2.0, "side": 0.0},
                "lfoot": (-0.15, 0.28, None),
                "rhand": (0.42, 0.50, 1.25), "relbow": (0.6, -0.4, -0.7), "rpalm": (-0.75, 0.0, 0.65)}),
        (0.31, {"hips": {"yaw": 2.0, "lean": 0.0, "shift": (0.0, 0.06)},
                "spine": {"twist": 0.0, "bend": -2.0, "side": -2.0},
                "rhand": (0.26, 0.26, 1.74), "relbow": (0.3, 0.6, -0.8), "rpalm": (-0.9, 0.1, 0.4)}),
        (0.40, {"hips": {"drop": 0.05, "shift": (0.0, 0.05), "yaw": 0.0, "lean": -2.0},
                "spine": {"twist": -2.0, "bend": -6.0, "side": -5.0},
                "rhand": (0.26, 0.22, 2.10), "relbow": (1.0, 0.0, 0.3), "rpalm": (-0.7, 0.6, 0.3),
                "lhand": (-0.32, 0.15, 1.00)}),
        (0.56, {"spine": {"twist": -4.0, "bend": -2.0, "side": -4.0},
                "rhand": (0.22, 0.38, 2.02), "rpalm": (-0.4, 0.7, -0.5)}),
        (0.82, {"hips": {"lean": 2.0}, "spine": {"twist": -4.0, "bend": 4.0, "side": -1.0},
                "rhand": (0.16, 0.52, 1.55), "relbow": (0.8, 0.0, -0.6), "rpalm": (-0.7, 0.1, -0.7)}),
        (1.25, {"hips": {"drop": 0.0, "shift": (0.0, 0.0), "yaw": 0.0, "lean": 0.0},
                "spine": {"twist": 0.0, "bend": 0.0, "side": 0.0},
                "lfoot": "idle", "rhand": (0.28, 0.20, 0.98), "relbow": (0.6, -0.6, -0.6), "rpalm": _PALM_HANG,
                "lhand": "idle", "lelbow": None}),
    ],
    "through": (0.31, 0.40),
    "hinge_arms": True,
}

THROWS = {"forehand": FOREHAND, "hammer": HAMMER, "scoober": SCOOBER}

_MARK = {"hips": {"drop": 0.20, "shift": (0.0, 0.0), "yaw": 0.0, "lean": 22.0},
         "spine": {"twist": 0.0, "bend": 14.0, "side": 0.0},
         "rfoot": (0.36, 0.02, None), "lfoot": (-0.36, -0.02, None),
         "rhand": (0.85, 0.30, 0.85), "relbow": (1.0, -0.3, -0.5),
         "lhand": (-0.85, 0.30, 0.85), "lelbow": (-1.0, -0.3, -0.5)}
MARK = {
    "release": 0.0,
    "keys": [
        (0.00, _MARK),
        (0.50, {"hips": {"drop": 0.24}, "rhand": (0.88, 0.32, 0.80), "lhand": (-0.88, 0.32, 0.80)}),
        (1.00, {"hips": {"drop": 0.20}, "rhand": _MARK["rhand"], "lhand": _MARK["lhand"]}),
    ],
}
STANCES = {"mark": MARK}

PALM_IN_R = (-1.0, 0.0, -0.3)
PALM_IN_L = (1.0, 0.0, -0.3)
CATCH = {
    "release": 0.25,
    "keys": [
        (0.00, {"rpalm": PALM_IN_R, "lpalm": PALM_IN_L}),
        (0.12, {"spine": {"twist": 0.0, "bend": 6.0, "side": 0.0},
                "rhand": (0.12, 0.56, 1.28), "relbow": (0.6, -0.3, -0.8), "rpalm": (0.0, 0.0, 1.0),
                "lhand": (0.02, 0.56, 1.72), "lelbow": (-0.8, -0.3, 0.0), "lpalm": (0.0, 0.0, -1.0)}),
        (0.25, {"rhand": (0.07, 0.58, 1.48), "lhand": (0.04, 0.58, 1.56)}),
        (0.45, {"spine": {"bend": 3.0}, "rhand": (0.08, 0.34, 1.38), "lhand": (0.05, 0.34, 1.46)}),
        (0.75, {"spine": {"twist": 0.0, "bend": 0.0, "side": 0.0}, "rhand": "idle", "lhand": "idle",
                "relbow": None, "lelbow": None, "rpalm": PALM_IN_R, "lpalm": PALM_IN_L}),
    ],
}
THROWS["catch"] = CATCH

CATCH_HIGH = {
    "release": 0.25,
    "keys": [
        (0.00, {}),
        (0.15, {"spine": {"twist": 4.0, "bend": -4.0, "side": -6.0},
                "rhand": (0.18, 0.28, 2.15), "relbow": (0.8, 0.0, 0.2), "lhand": (-0.30, 0.20, 1.20),
                "lelbow": (-1.0, 0.0, -0.4)}),
        (0.25, {"rhand": (0.15, 0.30, 2.25)}),
        (0.45, {"spine": {"bend": 2.0, "side": -2.0}, "rhand": (0.20, 0.30, 1.60), "relbow": (0.8, -0.2, -0.3)}),
        (0.75, {"spine": {"twist": 0.0, "bend": 0.0, "side": 0.0}, "rhand": "idle", "lhand": "idle",
                "relbow": None, "lelbow": None}),
    ],
}
CATCH_HIGH2 = {
    "release": 0.25,
    "keys": [
        (0.00, {"rpalm": PALM_IN_R, "lpalm": PALM_IN_L}),
        (0.15, {"spine": {"twist": 0.0, "bend": -6.0, "side": 0.0},
                "rhand": (0.17, 0.30, 2.05), "relbow": (0.8, 0.0, 0.2), "rpalm": (-0.6, 0.8, 0.0),
                "lhand": (-0.17, 0.30, 2.05), "lelbow": (-0.8, 0.0, 0.2), "lpalm": (0.6, 0.8, 0.0)}),
        (0.25, {"rhand": (0.14, 0.32, 2.08), "lhand": (-0.14, 0.32, 2.08)}),
        (0.45, {"spine": {"bend": 2.0}, "rhand": (0.14, 0.32, 1.45), "lhand": (-0.14, 0.32, 1.45),
                "relbow": (0.6, -0.2, -0.6), "lelbow": (-0.6, -0.2, -0.6)}),
        (0.75, {"spine": {"twist": 0.0, "bend": 0.0, "side": 0.0}, "rhand": "idle", "lhand": "idle",
                "relbow": None, "lelbow": None, "rpalm": PALM_IN_R, "lpalm": PALM_IN_L}),
    ],
}
CATCH_LOW = {
    "release": 0.25,
    "keys": [
        (0.00, {"rpalm": PALM_IN_R, "lpalm": PALM_IN_L}),
        (0.15, {"spine": {"twist": 0.0, "bend": 24.0, "side": 0.0},
                "rhand": (0.17, 0.52, 0.86), "relbow": (0.7, -0.3, -0.6), "rpalm": (-0.6, 0.8, 0.0),
                "lhand": (-0.17, 0.52, 0.86), "lelbow": (-0.7, -0.3, -0.6), "lpalm": (0.6, 0.8, 0.0)}),
        (0.25, {"rhand": (0.14, 0.50, 0.84), "lhand": (-0.14, 0.50, 0.84)}),
        (0.45, {"spine": {"bend": 10.0}, "rhand": (0.13, 0.30, 1.05), "lhand": (-0.13, 0.30, 1.05)}),
        (0.75, {"spine": {"twist": 0.0, "bend": 0.0, "side": 0.0}, "rhand": "idle", "lhand": "idle",
                "relbow": None, "lelbow": None, "rpalm": PALM_IN_R, "lpalm": PALM_IN_L}),
    ],
}
THROWS.update({"catch_high": CATCH_HIGH, "catch_high2": CATCH_HIGH2, "catch_low": CATCH_LOW})

LAYOUT = {
    "release": 0.35,
    "keys": [
        (0.00, {}),
        (0.15, {"hips": {"drop": 0.15, "shift": (0.0, 0.25), "yaw": 0.0, "lean": 35.0},
                "spine": {"twist": 0.0, "bend": 10.0, "side": 0.0},
                "rhand": (0.18, 0.75, 1.15), "lhand": (-0.18, 0.75, 1.15),
                "relbow": (0.4, 0.0, -0.9), "lelbow": (-0.4, 0.0, -0.9),
                "rfoot": (0.12, -0.10, None), "lfoot": (-0.12, 0.35, 0.25)}),
        (0.35, {"hips": {"drop": 0.62, "shift": (0.0, 0.85), "lean": 82.0},
                "spine": {"bend": 6.0},
                "rhand": (0.10, 2.50, 0.55), "lhand": (-0.32, 0.95, 0.45), "lelbow": (-0.8, 0.0, -0.6),
                "rfoot": (0.12, -0.30, 0.45), "lfoot": (-0.15, -0.10, 0.40)}),
        (0.60, {"hips": {"drop": 0.80, "shift": (0.0, 1.05), "lean": 88.0},
                "rhand": (0.12, 2.55, 0.16), "lhand": (-0.32, 1.00, 0.14),
                "rfoot": (0.12, -0.25, 0.10), "lfoot": (-0.15, -0.20, 0.10)}),
        (1.00, {"hips": {"drop": 0.80, "shift": (0.0, 1.05), "lean": 88.0},
                "rhand": (0.20, 2.35, 0.12), "lhand": (-0.30, 1.20, 0.12)}),
        (1.50, {"hips": {"drop": 0.45, "shift": (0.0, 0.90), "lean": 20.0},
                "spine": {"bend": 15.0},
                "rhand": (0.25, 1.10, 0.75), "lhand": (-0.25, 1.10, 0.75),
                "rfoot": (0.15, 0.40, None), "lfoot": (-0.15, 0.35, None)}),
    ],
}
THROWS["layout"] = LAYOUT
_L2 = {"rhand": (0.12, 2.45, 0.55), "lhand": (-0.12, 2.45, 0.55), "relbow": (0.5, 0.0, -0.8), "lelbow": (-0.5, 0.0, -0.8),
       "rpalm": (-0.6, 0.8, 0.0), "lpalm": (0.6, 0.8, 0.0)}
LAYOUT2 = {"release": LAYOUT["release"], "keys": []}
for _t, _k in LAYOUT["keys"]:
    _k = dict(_k)
    if _t >= 0.35 and _t <= 1.0:
        _k.update(_L2)
        _k["rhand"] = (0.12, _k["rhand"][1] if "rhand" in _k else 2.45, (LAYOUT["keys"][[x[0] for x in LAYOUT["keys"]].index(_t)][1]["rhand"][2]))
        _k["lhand"] = (-0.12, _k["rhand"][1], _k["rhand"][2])
    elif _t == 0.15:
        _k.update({"rpalm": (-0.6, 0.8, 0.0), "lpalm": (0.6, 0.8, 0.0)})
    LAYOUT2["keys"].append((_t, _k))
THROWS["layout2"] = LAYOUT2

_KNEEL = {"rfoot": (0.14, -0.48, 0.08), "lfoot": (-0.14, -0.48, 0.08)}
DROP_DOWN = {
    "release": 0.0,
    "keys": [
        (0.00, {}),
        (0.25, {"hips": {"drop": 0.22, "shift": (0.0, 0.0), "yaw": 0.0, "lean": 4.0},
                "rhand": (0.28, 0.15, 1.85), "lhand": (-0.28, 0.15, 1.85),
                "relbow": (1.0, 0.0, 0.3), "lelbow": (-1.0, 0.0, 0.3)}),
        (0.60, dict(_KNEEL, hips={"drop": 0.45, "shift": (0.0, -0.05), "lean": 2.0},
                    rhand=(0.22, 0.20, 1.50), lhand=(-0.22, 0.20, 1.50))),
        (1.10, {"hips": {"drop": 0.80, "shift": (0.0, 0.35), "lean": 85.0},
                "spine": {"bend": 5.0},
                "rfoot": (0.14, -0.55, 0.06), "lfoot": (-0.14, -0.55, 0.06),
                "rhand": (0.25, 1.40, 0.14), "lhand": (-0.25, 1.40, 0.14),
                "relbow": (0.8, 0.0, -0.3), "lelbow": (-0.8, 0.0, -0.3)}),
        (1.60, {"hips": {"drop": 0.82, "shift": (0.0, 0.38), "lean": 88.0},
                "rhand": (0.20, 1.20, 0.18), "lhand": (-0.20, 1.20, 0.18)}),
        (2.20, {"rhand": (0.12, 1.02, 0.24), "lhand": (-0.12, 1.02, 0.24)}),
    ],
}
PILE_DIVE = {
    "release": 0.0,
    "keys": [
        (0.00, {}),
        (0.15, {"hips": {"drop": 0.18, "shift": (0.0, 0.20), "yaw": 0.0, "lean": 30.0},
                "spine": {"twist": 0.0, "bend": 10.0, "side": 0.0},
                "rhand": (0.35, 0.70, 1.30), "lhand": (-0.35, 0.70, 1.30),
                "relbow": (0.8, 0.0, -0.5), "lelbow": (-0.8, 0.0, -0.5),
                "rfoot": (0.12, -0.10, None), "lfoot": (-0.12, 0.30, 0.25)}),
        (0.40, {"hips": {"drop": 0.55, "shift": (0.0, 0.70), "lean": 80.0},
                "rhand": (0.60, 1.75, 0.60), "lhand": (-0.60, 1.75, 0.60),
                "rfoot": (0.12, -0.30, 0.50), "lfoot": (-0.15, -0.15, 0.45)}),
        (0.70, {"hips": {"drop": 0.78, "shift": (0.0, 0.95), "lean": 88.0},
                "spine": {"bend": 4.0},
                "rhand": (0.40, 1.65, 0.18), "lhand": (-0.40, 1.65, 0.18),
                "relbow": (1.0, 0.0, 0.0), "lelbow": (-1.0, 0.0, 0.0),
                "rfoot": (0.15, -0.25, 0.10), "lfoot": (-0.15, -0.25, 0.10)}),
        (1.20, {"rhand": (0.30, 1.55, 0.16), "lhand": (-0.30, 1.55, 0.16)}),
        (1.70, {"hips": {"drop": 0.80, "shift": (0.0, 0.98), "lean": 88.0},
                "rhand": (0.22, 1.50, 0.15), "lhand": (-0.22, 1.50, 0.15)}),
    ],
}
PILE_KNEEL = {
    "release": 0.0,
    "keys": [
        (0.00, {}),
        (0.35, dict(_KNEEL, hips={"drop": 0.45, "shift": (0.0, 0.0), "yaw": 0.0, "lean": 28.0},
                    spine={"twist": 0.0, "bend": 15.0, "side": 0.0},
                    rhand=(0.35, 0.65, 0.70), lhand=(-0.35, 0.65, 0.70),
                    relbow=(0.9, 0.0, -0.3), lelbow=(-0.9, 0.0, -0.3))),
        (0.80, {"hips": {"drop": 0.45, "shift": (0.0, 0.05), "lean": 40.0},
                "rhand": (0.42, 0.88, 0.49), "lhand": (-0.42, 0.88, 0.49)}),
        (1.30, {"hips": {"drop": 0.45, "shift": (0.0, 0.02), "lean": 34.0},
                "spine": {"side": 6.0},
                "rhand": (0.30, 0.75, 0.63), "lhand": (-0.38, 0.82, 0.55)}),
        (1.80, {"hips": {"drop": 0.45, "shift": (0.0, 0.06), "lean": 42.0},
                "spine": {"side": -4.0},
                "rhand": (0.44, 0.92, 0.45), "lhand": (-0.40, 0.90, 0.47)}),
        (2.40, {"hips": {"drop": 0.45, "shift": (0.0, 0.04), "lean": 38.0},
                "spine": {"side": 0.0},
                "rhand": (0.36, 0.84, 0.51), "lhand": (-0.36, 0.84, 0.51)}),
    ],
}
PILE_LEAN = {
    "release": 0.0,
    "keys": [
        (0.00, {}),
        (0.35, {"hips": {"drop": 0.08, "shift": (0.0, -0.06), "yaw": 0.0, "lean": 28.0},
                "spine": {"twist": 0.0, "bend": 8.0, "side": 0.0},
                "rfoot": (0.18, 0.06, 0.0), "lfoot": (-0.18, -0.12, 0.0),
                "rhand": (0.32, 0.48, 1.10), "lhand": (-0.32, 0.48, 1.10),
                "relbow": (0.9, 0.0, -0.3), "lelbow": (-0.9, 0.0, -0.3)}),
        (0.90, {"hips": {"drop": 0.09, "shift": (0.0, -0.04), "lean": 34.0},
                "rhand": (0.36, 0.54, 1.04), "lhand": (-0.34, 0.52, 1.06)}),
        (1.50, {"hips": {"drop": 0.08, "lean": 30.0}, "spine": {"side": 5.0},
                "rhand": (0.28, 0.50, 1.08), "lhand": (-0.38, 0.56, 1.04)}),
        (2.10, {"hips": {"drop": 0.09, "lean": 32.0}, "spine": {"side": -4.0},
                "rhand": (0.36, 0.52, 1.05), "lhand": (-0.34, 0.52, 1.05)}),
    ],
}
KNEES_HEAD = {
    "release": 0.0,
    "keys": [
        (0.00, {}),
        (0.30, {"hips": {"drop": 0.20, "shift": (0.0, 0.0), "yaw": 0.0, "lean": 15.0},
                "spine": {"twist": 0.0, "bend": 15.0, "side": 0.0},
                "rhand": (0.14, 0.22, 1.55), "lhand": (-0.14, 0.22, 1.55),
                "relbow": (1.0, 0.3, 0.2), "lelbow": (-1.0, 0.3, 0.2)}),
        (0.80, dict(_KNEEL, hips={"drop": 0.45, "shift": (0.0, -0.02), "lean": 22.0},
                    spine={"bend": 28.0},
                    rhand=(0.12, 0.28, 1.20), lhand=(-0.12, 0.28, 1.20))),
        (1.80, {"hips": {"drop": 0.45, "shift": (0.0, 0.0), "lean": 30.0},
                "spine": {"bend": 34.0},
                "rhand": (0.11, 0.32, 1.12), "lhand": (-0.11, 0.32, 1.12)}),
    ],
}

PILE_PAD = 0.5


def held(spec):
    cur = {}
    for _t, k in spec["keys"]:
        for name, v in k.items():
            if isinstance(v, dict):
                d = dict(cur.get(name) or {})
                d.update(v)
                cur[name] = d
            else:
                cur[name] = v
    return cur


def looped(spec, keys):
    h = held(spec)
    out = [(0.0, h)]
    for t, k in keys:
        c = {n: (dict(h.get(n) or {}, **v) if isinstance(v, dict) else v) for n, v in k.items()}
        out.append((t, c))
    end = max(t for t, _ in keys) + 0.4
    back = {n: h[n] for n in set(n for _t, k in keys for n in k) if n in h}
    out.append((end, back))
    return {"release": 0.0, "keys": out}


for _spec in (DROP_DOWN, PILE_DIVE, PILE_KNEEL, PILE_LEAN, KNEES_HEAD):
    _spec["keys"].append((_spec["keys"][-1][0] + PILE_PAD, {}))

DROP_DOWN_LOOP = looped(DROP_DOWN, [
    (0.45, {"spine": {"bend": 10.0, "side": 3.0}, "rhand": (0.14, 1.06, 0.30), "lhand": (-0.10, 1.00, 0.22)}),
    (0.95, {"spine": {"bend": 2.0, "side": -3.0}, "rhand": (0.10, 1.00, 0.22), "lhand": (-0.14, 1.06, 0.30)}),
    (1.40, {"spine": {"bend": 8.0, "side": 0.0}}),
])
PILE_DIVE_LOOP = looped(PILE_DIVE, [
    (0.40, {"hips": {"shift": (0.06, 0.98), "yaw": 6.0}, "spine": {"twist": -8.0, "side": 5.0},
            "rhand": (0.34, 1.58, 0.20), "lhand": (-0.12, 1.42, 0.14)}),
    (0.85, {"hips": {"shift": (-0.04, 1.00), "yaw": -5.0}, "spine": {"twist": 7.0, "side": -4.0},
            "rhand": (0.14, 1.44, 0.14), "lhand": (-0.34, 1.60, 0.20)}),
    (1.30, {"hips": {"shift": (0.02, 0.96), "yaw": 2.0}, "spine": {"twist": 0.0, "side": 0.0}}),
])
PILE_KNEEL_LOOP = looped(PILE_KNEEL, [
    (0.30, {"hips": {"lean": 44.0}, "rhand": (0.40, 0.96, 0.45), "lhand": (-0.36, 0.86, 0.59)}),
    (0.60, {"hips": {"lean": 32.0}, "rhand": (0.36, 0.84, 0.57), "lhand": (-0.38, 0.92, 0.45)}),
    (0.90, {"hips": {"lean": 42.0}, "spine": {"side": 5.0}, "rhand": (0.42, 0.94, 0.43), "lhand": (-0.34, 0.84, 0.59)}),
    (1.30, {"hips": {"lean": 34.0}, "spine": {"side": -3.0}, "rhand": (0.34, 0.86, 0.57), "lhand": (-0.40, 0.90, 0.45)}),
])
PILE_LEAN_LOOP = looped(PILE_LEAN, [
    (0.35, {"hips": {"lean": 36.0}, "rhand": (0.38, 0.58, 1.00), "lhand": (-0.34, 0.50, 1.08)}),
    (0.70, {"hips": {"lean": 28.0}, "rhand": (0.34, 0.50, 1.08), "lhand": (-0.38, 0.58, 1.00)}),
    (1.05, {"hips": {"lean": 35.0}, "spine": {"side": 4.0}, "rhand": (0.40, 0.56, 1.02), "lhand": (-0.32, 0.50, 1.08)}),
    (1.45, {"hips": {"lean": 29.0}, "spine": {"side": -3.0}}),
])
KNEES_HEAD_LOOP = looped(KNEES_HEAD, [
    (1.20, {"hips": {"lean": 24.0}, "spine": {"bend": 22.0, "side": 4.0}}),
    (2.40, {"hips": {"lean": 34.0}, "spine": {"bend": 38.0, "side": -3.0}}),
])
CHEER_JUMP = {
    "release": 0.0,
    "keys": [
        (0.00, {"hips": {"drop": 0.18, "shift": (0.0, 0.03), "yaw": 0.0, "lean": 14.0},
                "spine": {"twist": 0.0, "bend": 8.0, "side": 0.0},
                "rfoot": (0.15, 0.0, 0.08), "lfoot": (-0.15, 0.0, 0.08),
                "rhand": (0.32, 0.18, 1.55), "lhand": (-0.32, 0.18, 1.55),
                "relbow": (1.0, 0.0, 0.2), "lelbow": (-1.0, 0.0, 0.2)}),
        (0.14, {"hips": {"drop": 0.0, "lean": 4.0}, "spine": {"bend": 0.0},
                "rhand": (0.30, 0.10, 2.15), "lhand": (-0.30, 0.10, 2.15)}),
        (0.38, {"hips": {"drop": -0.30, "lean": 0.0},
                "rfoot": (0.15, -0.06, 0.38), "lfoot": (-0.15, -0.06, 0.38),
                "rhand": (0.34, 0.06, 2.45), "lhand": (-0.34, 0.06, 2.45)}),
        (0.62, {"hips": {"drop": 0.0, "lean": 6.0},
                "rfoot": (0.15, 0.0, 0.08), "lfoot": (-0.15, 0.0, 0.08),
                "rhand": (0.32, 0.14, 2.05), "lhand": (-0.32, 0.14, 2.05)}),
        (0.80, {"hips": {"drop": 0.18, "lean": 14.0}, "spine": {"bend": 8.0},
                "rhand": (0.32, 0.18, 1.55), "lhand": (-0.32, 0.18, 1.55)}),
    ],
}
THROWS.update({"drop_down": DROP_DOWN, "pile_dive": PILE_DIVE, "pile_kneel": PILE_KNEEL, "knees_head": KNEES_HEAD,
               "pile_lean": PILE_LEAN, "pile_lean_after": PILE_LEAN_LOOP,
               "drop_down_after": DROP_DOWN_LOOP, "pile_dive_after": PILE_DIVE_LOOP,
               "pile_kneel_after": PILE_KNEEL_LOOP, "knees_head_after": KNEES_HEAD_LOOP, "cheer_jump": CHEER_JUMP})

TAP_T = 0.26
_TAP_ARMS = {"rhand": (-0.04, 0.40, 1.16), "relbow": (0.7, -0.2, -0.5), "lhand": (-0.20, 0.36, 1.19),
             "lelbow": (-0.8, -0.2, -0.4)}
_tap_keys = [(0.00, dict({"hips": {"drop": 0.08, "shift": (0.0, 0.03), "yaw": -12.0, "lean": 10.0},
                          "spine": {"twist": -15.0, "bend": 5.0, "side": 0.0},
                          "lfoot": (-0.10, 0.14, 0.08), "rfoot": (0.16, 0.22, 0.22)}, **_TAP_ARMS))]
for _h in range(3):
    _t = _h * TAP_T
    _tap_keys += [
        (_t + 0.10, {"hips": {"drop": 0.04}, "lfoot": (-0.10, -0.18, 0.08)}),
        (_t + 0.17, {"hips": {"drop": -0.06}, "lfoot": (-0.10, -0.02, 0.20)}),
        (_t + TAP_T, {"hips": {"drop": 0.08}, "lfoot": (-0.10, 0.14, 0.08)}),
    ]
PULL_TAPS = {"release": 0.0, "keys": _tap_keys}
THROWS["pull_taps"] = PULL_TAPS

HOLD = {"rhand": (0.28, 0.18, 0.95), "relbow": (0.6, -0.6, -0.6)}
IDLE_END = {"hips": {"drop": 0.0, "shift": (0.0, 0.0), "yaw": 0.0, "lean": 0.0},
            "spine": {"twist": 0.0, "bend": 0.0, "side": 0.0},
            "rfoot": "idle", "rhand": (0.28, 0.20, 0.98), "relbow": (0.6, -0.6, -0.6), "lhand": "idle", "lelbow": None}
HIGH_FOREHAND = {
    "release": 0.35,
    "keys": [
        (0.00, dict(HOLD)),
        (0.05, dict(HOLD)),
        (0.23, {"hips": {"drop": 0.02, "shift": (0.05, 0.0), "yaw": 20.0, "lean": 0.0},
                "spine": {"twist": 18.0, "bend": 0.0, "side": -6.0},
                "rhand": (0.45, -0.20, 1.50), "relbow": (0.7, -0.4, 0.3), "lhand": (-0.40, 0.10, 1.10)}),
        (0.35, {"hips": {"yaw": 2.0}, "spine": {"twist": -4.0, "side": -8.0},
                "rhand": (0.42, 0.40, 1.58), "relbow": (0.6, 0.0, 0.2)}),
        (0.50, {"spine": {"twist": -16.0}, "rhand": (0.25, 0.70, 1.40), "relbow": (0.6, 0.3, -0.3)}),
        (1.05, dict(IDLE_END)),
    ],
}
HIGH_BACKHAND = {
    "release": 0.45,
    "keys": [
        (0.00, dict(HOLD)),
        (0.10, dict(HOLD)),
        (0.30, {"hips": {"drop": 0.02, "shift": (-0.05, 0.0), "yaw": -25.0, "lean": 0.0},
                "spine": {"twist": -30.0, "bend": 0.0, "side": 4.0},
                "rhand": (-0.45, -0.05, 1.50), "relbow": (-0.3, 0.9, 0.3), "lhand": (-0.35, 0.25, 1.20)}),
        (0.45, {"hips": {"yaw": 0.0}, "spine": {"twist": 0.0},
                "rhand": (-0.30, 0.45, 1.58), "relbow": (0.5, 0.3, 0.6)}),
        (0.60, {"spine": {"twist": 15.0}, "rhand": (0.25, 0.65, 1.40), "relbow": (0.6, 0.3, 0.0)}),
        (1.15, dict(IDLE_END)),
    ],
}
LOW_FOREHAND = {
    "release": 0.40,
    "keys": [
        (0.00, dict(HOLD)),
        (0.25, {"hips": {"drop": 0.30, "shift": (0.35, 0.05), "yaw": 25.0, "lean": 22.0},
                "spine": {"twist": 18.0, "bend": 25.0, "side": 15.0},
                "rfoot": (0.95, 0.20, None), "rhand": (0.75, -0.10, 0.58), "relbow": (0.3, -1.0, -0.3),
                "lhand": (-0.45, 0.05, 0.85)}),
        (0.40, {"hips": {"drop": 0.34, "shift": (0.42, 0.10), "yaw": 5.0, "lean": 24.0},
                "spine": {"twist": -5.0, "bend": 28.0, "side": 20.0},
                "rhand": (0.90, 0.45, 0.55), "relbow": (0.2, -0.3, -1.0)}),
        (0.58, {"hips": {"drop": 0.28, "shift": (0.38, 0.12), "yaw": -8.0, "lean": 18.0},
                "spine": {"twist": -15.0, "bend": 22.0, "side": 14.0},
                "rhand": (0.70, 0.75, 0.70), "relbow": (0.5, 0.2, -1.0)}),
        (1.20, dict(IDLE_END)),
    ],
}
LOW_BACKHAND = {
    "release": 0.40,
    "keys": [
        (0.00, dict(HOLD)),
        (0.25, {"hips": {"drop": 0.30, "shift": (-0.35, 0.10), "yaw": -30.0, "lean": 22.0},
                "spine": {"twist": -35.0, "bend": 25.0, "side": -15.0},
                "rfoot": (-0.70, 0.45, None), "rhand": (-0.75, -0.15, 0.60), "relbow": (-0.3, 0.9, 0.0),
                "lhand": (-0.20, -0.30, 0.90)}),
        (0.40, {"hips": {"drop": 0.34, "shift": (-0.42, 0.15), "yaw": -10.0, "lean": 24.0},
                "spine": {"twist": -10.0, "bend": 28.0, "side": -18.0},
                "rhand": (-0.80, 0.45, 0.55), "relbow": (-0.6, 0.6, -0.4)}),
        (0.58, {"hips": {"drop": 0.28, "shift": (-0.36, 0.15), "yaw": 5.0, "lean": 18.0},
                "spine": {"twist": 10.0, "bend": 22.0, "side": -12.0},
                "rhand": (-0.40, 0.80, 0.70), "relbow": (0.0, 0.6, -0.6)}),
        (1.20, dict(IDLE_END)),
    ],
}
FAKE = {
    "release": 0.18,
    "keys": [
        (0.00, dict(HOLD)),
        (0.18, {"hips": {"drop": 0.05, "shift": (0.05, 0.0), "yaw": 15.0, "lean": 0.0},
                "spine": {"twist": 15.0, "bend": 0.0, "side": -4.0},
                "rhand": (0.40, 0.05, 1.60), "relbow": (0.7, -0.3, 0.3), "lhand": (-0.35, 0.15, 1.00)}),
        (0.40, {"hips": {"drop": 0.0, "shift": (0.0, 0.0), "yaw": 0.0, "lean": 0.0},
                "spine": {"twist": 0.0, "bend": 0.0, "side": 0.0},
                "rhand": (0.28, 0.18, 0.95), "relbow": (0.6, -0.6, -0.6), "lhand": "idle", "lelbow": None}),
    ],
}
THROWS.update({"high_forehand": HIGH_FOREHAND, "high_backhand": HIGH_BACKHAND, "low_forehand": LOW_FOREHAND,
               "low_backhand": LOW_BACKHAND, "fake": FAKE})

STAND = {"hips": {"drop": 0.10, "shift": (0.0, 0.0), "yaw": 0.0, "lean": 6.0},
         "spine": {"twist": 0.0, "bend": 6.0, "side": 0.0},
         "rfoot": (0.16, 0.06, None), "lfoot": (-0.16, -0.02, None), "ryaw": 0.0, "lyaw": 0.0,
         "rhand": (0.26, 0.24, 0.95), "relbow": (0.6, -0.6, -0.6), "rwrist": 0.0, "rpalm": (-1.0, 0.0, -0.3),
         "lhand": (0.02, 0.30, 0.97), "lelbow": (-0.6, -0.5, -0.6)}
RECOVER = {"hips": {"drop": 0.08, "shift": (0.0, 0.10), "yaw": 0.0, "lean": 4.0},
           "spine": {"twist": 0.0, "bend": 4.0, "side": 0.0},
           "rfoot": (0.18, 0.30, None), "lfoot": (-0.16, -0.02, None), "ryaw": 0.0, "lyaw": 0.0,
           "rhand": (0.28, 0.22, 0.98), "relbow": (0.6, -0.6, -0.6), "rwrist": 0.0, "rpalm": (-1.0, 0.0, -0.3),
           "lhand": "idle", "lelbow": None}
BACKHAND_FULL = {
    "release": 0.90,
    "keys": [
        (0.00, dict(STAND)),
        (0.12, {"hips": {"drop": 0.14, "yaw": -45.0}, "spine": {"twist": -10.0, "bend": 10.0},
                "lfoot": (-0.10, -0.06, None), "lyaw": -50.0,
                "rhand": (0.02, 0.14, 0.95), "relbow": (0.5, 0.2, -0.8), "rwrist": -5.0, "rpalm": (-1.0, 0.0, -0.3), "rside": 1.0,
                "lhand": (-0.12, 0.22, 0.95)}),
        (0.28, {"hips": {"drop": 0.18, "shift": (0.0, -0.04), "yaw": -82.0, "lean": 12.0},
                "spine": {"twist": -30.0, "bend": 14.0, "side": -2.0},
                "rfoot": (0.06, 0.24, None), "ryaw": -50.0, "lfoot": (-0.06, -0.12, None), "lyaw": -88.0,
                "rhand": (-0.26, -0.12, 0.88), "relbow": (0.2, 1.0, -0.5), "rwrist": -12.0,
                "lhand": (-0.30, 0.06, 0.95), "lelbow": (-0.7, 0.2, -0.6)}),
        (0.52, {"hips": {"drop": 0.32, "shift": (0.0, 0.30), "yaw": -80.0, "lean": 16.0},
                "spine": {"twist": -32.0, "bend": 20.0, "side": 18.0},
                "rfoot": (0.10, 1.15, None), "ryaw": -25.0, "lfoot": (-0.06, -0.16, None), "lyaw": -90.0,
                "rhand": (-0.28, 0.16, 0.82), "relbow": (0.2, 1.0, -0.5), "rwrist": -15.0,
                "lhand": (-0.36, 0.05, 0.84)}),
        (0.76, {"hips": {"drop": 0.34, "shift": (0.0, 0.40), "yaw": -60.0, "lean": 12.0},
                "spine": {"twist": -14.0, "bend": 14.0, "side": 14.0},
                "rhand": (-0.32, 0.45, 1.10), "relbow": (0.2, 1.0, -0.4), "rwrist": -10.0,
                "lhand": (-0.40, 0.00, 0.86)}),
        (0.84, {"hips": {"drop": 0.34, "shift": (0.0, 0.43), "yaw": -52.0, "lean": 12.0},
                "spine": {"twist": -7.0, "bend": 13.0, "side": 13.0},
                "rhand": (-0.32, 0.90, 1.15), "relbow": (0.2, 1.0, -0.4), "rwrist": -10.0,
                "lhand": (-0.42, -0.06, 0.85)}),
        (0.90, {"hips": {"drop": 0.34, "shift": (0.0, 0.44), "yaw": -45.0, "lean": 12.0},
                "spine": {"twist": 0.0, "bend": 12.0, "side": 12.0},
                "rhand": (-0.34, 1.30, 1.17), "relbow": (0.1, 0.5, -0.9), "rwrist": 0.0,
                "lhand": (-0.45, -0.12, 0.84)}),
        (0.95, {"hips": {"drop": 0.34, "shift": (0.0, 0.45), "yaw": -43.0, "lean": 12.0},
                "spine": {"twist": 3.0, "bend": 12.0, "side": 12.0},
                "rhand": (-0.33, 1.38, 1.16), "relbow": (0.2, 0.4, -0.9), "rwrist": 0.0,
                "lhand": (-0.46, -0.15, 0.83)}),
        (1.05, {"hips": {"yaw": -38.0}, "spine": {"twist": 10.0, "bend": 12.0, "side": 12.0},
                "rhand": (-0.30, 1.40, 1.16), "relbow": (0.4, 0.3, -0.9), "rwrist": 0.0,
                "lhand": (-0.50, -0.22, 0.82)}),
        (1.45, {"hips": {"drop": 0.33, "yaw": -30.0}, "spine": {"twist": 18.0},
                "rhand": (-0.14, 1.46, 1.12), "relbow": (0.5, 0.3, -0.8)}),
        (2.00, {"hips": {"drop": 0.30, "yaw": -28.0}, "spine": {"twist": 20.0},
                "rhand": (-0.10, 1.44, 1.00)}),
        (2.65, dict(RECOVER, rside=0.0)),
    ],
    "through": (0.76, 0.84, 0.90, 0.95, 1.05, 1.45),
}
FOREHAND_FAKE = {
    "release": 0.62,
    "keys": [
        (0.00, dict(STAND)),
        (0.22, {"hips": {"drop": 0.18, "shift": (0.10, -0.02), "yaw": 22.0, "lean": 12.0},
                "spine": {"twist": 22.0, "bend": 12.0, "side": 6.0},
                "rfoot": (0.62, 0.18, None), "ryaw": 25.0,
                "rhand": (0.66, 0.30, 1.00), "relbow": (0.3, -1.0, -0.6), "rwrist": 55.0, "rpalm": (0.0, 0.0, 1.0),
                "lhand": (-0.40, 0.18, 0.95), "lelbow": (-1.0, -0.2, -0.5)}),
        (0.45, {"hips": {"drop": 0.22, "shift": (0.18, 0.02), "yaw": 24.0, "lean": 14.0},
                "spine": {"twist": 26.0, "bend": 14.0, "side": 10.0},
                "rhand": (0.66, 0.26, 0.98), "relbow": (0.3, -1.0, -0.6), "rwrist": 75.0,
                "lhand": (-0.46, 0.12, 0.95)}),
        (0.62, {"hips": {"drop": 0.22, "shift": (0.22, 0.10), "yaw": 4.0, "lean": 14.0},
                "spine": {"twist": -2.0, "bend": 14.0, "side": 12.0},
                "rhand": (0.62, 0.45, 1.02), "relbow": (0.2, -0.9, -0.8), "rwrist": -10.0,
                "lhand": (-0.50, 0.05, 0.95)}),
        (0.78, {"hips": {"yaw": -6.0}, "spine": {"twist": -14.0, "side": 8.0},
                "rhand": (0.48, 0.72, 1.04), "relbow": (0.3, -0.4, -1.0), "rwrist": -25.0}),
        (1.30, {"hips": {"drop": 0.18}, "rhand": (0.47, 0.74, 1.04), "rwrist": -15.0}),
        (1.90, dict(RECOVER)),
    ],
}
FOREHAND_FULL = {
    "release": 0.0,
    "keys": [
        (0.00, dict(STAND, rhand=(0.55, 0.42, 0.86), relbow=(0.3, -1.0, -0.6), rwrist=-30.0, rpalm=(0.0, 0.0, 1.0))),
        (0.16, {"hips": {"yaw": -6.0}, "spine": {"twist": -14.0, "side": 8.0},
                "rhand": (0.40, 0.62, 1.00), "relbow": (0.3, -0.4, -1.0), "rwrist": -25.0}),
        (0.68, {"rhand": (0.38, 0.66, 1.00), "rwrist": -15.0}),
        (1.30, dict(RECOVER)),
    ],
}
LOW_FOREHAND_FULL = {
    "release": 0.66,
    "keys": [
        (0.00, dict(STAND)),
        (0.20, {"hips": {"drop": 0.06, "yaw": 18.0}, "spine": {"twist": 20.0, "bend": 2.0, "side": -6.0},
                "rhand": (0.38, 0.05, 1.45), "relbow": (0.8, -0.4, 0.2), "rwrist": 8.0, "rpalm": (0.3, 0.0, 1.0),
                "lhand": (-0.40, 0.20, 1.10), "lelbow": (-1.0, 0.0, -0.3)}),
        (0.36, {"hips": {"drop": 0.10, "yaw": 22.0}, "spine": {"twist": 26.0, "side": -8.0},
                "rhand": (0.45, -0.08, 1.70), "relbow": (0.9, -0.3, 0.4), "rwrist": 10.0,
                "lhand": (-0.55, 0.20, 1.20)}),
        (0.54, {"hips": {"drop": 0.32, "shift": (0.38, 0.04), "yaw": 22.0, "lean": 24.0},
                "spine": {"twist": 18.0, "bend": 24.0, "side": 16.0},
                "rfoot": (1.00, 0.24, None), "ryaw": 40.0, "lfoot": (-0.18, -0.04, None), "lyaw": 10.0,
                "rhand": (0.98, -0.06, 0.64), "relbow": (0.4, -0.8, -0.6), "rwrist": 60.0, "rpalm": (0.0, 0.0, 1.0),
                "lhand": (-0.55, 0.10, 1.10)}),
        (0.60, {"hips": {"drop": 0.34, "shift": (0.42, 0.07), "yaw": 14.0, "lean": 25.0},
                "spine": {"twist": 7.0, "bend": 26.0, "side": 18.0},
                "rhand": (1.00, 0.10, 0.62), "relbow": (0.4, -0.8, -0.8), "rwrist": 100.0,
                "lhand": (-0.57, 0.08, 1.10)}),
        (0.66, {"hips": {"drop": 0.36, "shift": (0.44, 0.10), "yaw": 6.0, "lean": 26.0},
                "spine": {"twist": -4.0, "bend": 28.0, "side": 20.0},
                "rhand": (1.05, 0.50, 0.58), "relbow": (0.3, -0.6, -1.0), "rwrist": -10.0,
                "lhand": (-0.60, 0.05, 1.10)}),
        (0.82, {"hips": {"drop": 0.34, "yaw": -6.0}, "spine": {"twist": -14.0, "side": 16.0},
                "rhand": (0.95, 1.10, 0.64), "relbow": (0.5, 0.2, -1.0), "rwrist": -25.0,
                "lhand": (-0.62, -0.05, 1.15)}),
        (1.25, {"hips": {"drop": 0.30}, "rhand": (0.93, 1.12, 0.68)}),
        (1.85, dict(RECOVER)),
    ],
    "through": (0.66,),
}

OVERHAND_FULL = {
    "release": 0.62,
    "keys": [
        (0.00, dict(STAND)),
        (0.20, {"hips": {"drop": 0.08, "yaw": 15.0, "lean": 4.0}, "spine": {"twist": 15.0, "bend": 4.0, "side": 0.0},
                "rhand": (0.50, -0.05, 0.85), "relbow": (0.3, -0.2, -1.0), "rwrist": 10.0, "rpalm": (0.0, 0.0, -1.0),
                "lhand": (-0.30, 0.25, 1.15), "lelbow": (-1.0, 0.0, -0.4)}),
        (0.38, {"hips": {"drop": 0.08, "shift": (0.06, -0.08), "yaw": 28.0, "lean": -2.0},
                "spine": {"twist": 32.0, "bend": 0.0, "side": -6.0},
                "rfoot": (0.18, -0.10, None),
                "rhand": (0.85, -0.45, 1.30), "relbow": (0.2, -0.4, -1.0), "rwrist": 35.0,
                "lhand": (-0.42, 0.25, 1.20), "lelbow": (-1.0, 0.0, -0.3)}),
        (0.52, {"hips": {"drop": 0.15, "shift": (0.04, 0.06), "yaw": 12.0, "lean": 8.0},
                "spine": {"twist": 12.0, "bend": 8.0, "side": -6.0},
                "lfoot": (-0.18, 0.32, None),
                "rhand": (0.75, 0.40, 1.60), "relbow": (0.3, -0.6, -0.8), "rwrist": 30.0,
                "lhand": (-0.45, 0.20, 1.10)}),
        (0.62, {"hips": {"drop": 0.28, "shift": (0.02, 0.18), "yaw": 0.0, "lean": 24.0},
                "spine": {"twist": -6.0, "bend": 22.0, "side": -4.0},
                "rhand": (0.24, 0.85, 0.55), "relbow": (0.4, -0.3, -0.9), "rwrist": -15.0,
                "lhand": (-0.46, 0.12, 1.00)}),
        (0.68, {"hips": {"drop": 0.28, "shift": (0.01, 0.20), "yaw": -4.0, "lean": 24.0},
                "spine": {"twist": -14.0, "bend": 24.0},
                "rhand": (0.10, 0.85, 0.50), "relbow": (0.4, -0.2, -0.9), "rwrist": -30.0}),
        (0.85, {"hips": {"drop": 0.24, "shift": (0.0, 0.18), "yaw": -10.0, "lean": 20.0},
                "spine": {"twist": -24.0, "bend": 20.0, "side": 0.0},
                "rhand": (-0.25, 0.65, 0.65), "relbow": (0.6, 0.0, -0.8), "rwrist": -20.0,
                "lhand": (-0.45, 0.00, 0.95)}),
        (1.30, {"hips": {"drop": 0.18}, "rhand": (-0.25, 0.60, 0.72), "rwrist": -10.0}),
        (1.90, dict(RECOVER)),
    ],
    "through": (0.52, 0.62, 0.68),
}


def quicker(spec, release):
    r0 = spec["release"]
    k = release / r0
    keys = []
    for t, c in spec["keys"]:
        keys.append((t * k if t <= r0 + 1e-9 else release + (t - r0), c))
    return {"release": release, "keys": keys,
            "through": tuple(t * k if t <= r0 + 1e-9 else release + (t - r0) for t in spec.get("through", ()))}

THROWS.update({"backhand_full": BACKHAND_FULL, "backhand_keyed": quicker(BACKHAND_FULL, 0.40),
               "forehand_full": FOREHAND_FULL, "forehand": FOREHAND_FULL, "forehand_fake": quicker(FOREHAND_FAKE, 0.30),
               "low_forehand_full": LOW_FOREHAND_FULL, "low_forehand": quicker(LOW_FOREHAND_FULL, 0.40)})
THROWS.update({"forehand_bounce_full": OVERHAND_FULL, "forehand_bounce": quicker(OVERHAND_FULL, 0.45)})

_NAIL = (0.04, 0.36, 1.27)
_NAIL_LOW = (0.00, 0.22, 0.42)
_ARMS_R = (0.74, 0.10, 1.38)
_ARMS_L = (-0.74, 0.10, 1.38)
FREESTYLE_AT = {"nail": 0.30, "drop": 1.70, "nail_low": 2.12, "pop": 3.42, "land": 4.20, "rolled": 5.30,
                "flip": 5.45, "blind": 6.48}
FREESTYLE = {
    "release": 0.0,
    "keys": [
        (0.00, {}),
        (FREESTYLE_AT["nail"], {"spine": {"twist": 0.0, "bend": 4.0, "side": 0.0},
                                "rhand": _NAIL, "relbow": (0.8, -0.3, -0.5), "rpalm": (0.0, -1.0, 0.0),
                                "lhand": (-0.55, 0.22, 1.15), "lelbow": (-1.0, -0.3, -0.3)}),
        (0.80, {"rhand": (0.07, 0.40, 1.30)}),
        (1.25, {"rhand": (0.02, 0.34, 1.26)}),
        (FREESTYLE_AT["drop"], {"rhand": _NAIL}),
        (1.84, {"rhand": (0.30, 0.10, 0.80), "relbow": (0.9, -0.4, -0.2),
                "hips": {"drop": 0.20, "shift": (0.0, -0.04), "yaw": 0.0, "lean": 14.0}}),
        (2.04, {"hips": {"drop": 0.42, "shift": (0.0, -0.10), "yaw": 0.0, "lean": 38.0},
                "spine": {"twist": 0.0, "bend": 40.0, "side": 0.0},
                "rfoot": (0.42, 0.04, None), "lfoot": (-0.42, 0.04, None),
                "rhand": (0.02, 0.12, 0.36), "relbow": (0.0, -0.6, -1.0), "rpalm": (0.0, -1.0, 0.0),
                "lhand": (-0.62, 0.30, 0.70), "lelbow": (-1.0, -0.2, -0.4)}),
        (FREESTYLE_AT["nail_low"], {"rhand": _NAIL_LOW}),
        (2.80, {"rhand": (0.02, 0.24, 0.44)}),
        (3.30, {"rhand": (0.00, 0.21, 0.41)}),
        (FREESTYLE_AT["pop"], {"rhand": (0.03, 0.28, 0.66)}),
        (3.75, {"hips": {"drop": 0.12, "shift": (0.0, 0.0), "yaw": 0.0, "lean": 6.0},
                "spine": {"twist": 0.0, "bend": 2.0, "side": 0.0},
                "rfoot": (0.22, 0.0, None), "lfoot": (-0.22, 0.0, None),
                "rhand": (0.45, 0.20, 1.20), "relbow": (1.0, -0.4, -0.3), "rpalm": (0.0, 0.0, -1.0),
                "lhand": (-0.55, 0.20, 1.30), "lelbow": (-1.0, -0.3, -0.2), "lpalm": (0.0, 0.0, -1.0)}),
        (FREESTYLE_AT["land"], {"hips": {"drop": 0.04, "shift": (0.0, 0.0), "yaw": 0.0, "lean": 0.0},
                                "spine": {"twist": 0.0, "bend": -2.0, "side": 10.0},
                                "rhand": _ARMS_R, "relbow": (0.0, -0.5, -1.0), "lhand": _ARMS_L, "lelbow": (0.0, -0.5, -1.0)}),
        (4.75, {"spine": {"side": 0.0}}),
        (FREESTYLE_AT["rolled"], {"spine": {"side": 10.0}}),
        (FREESTYLE_AT["flip"], {"rhand": (0.62, 0.22, 1.62), "relbow": (1.0, -0.3, -0.4), "rpalm": (0.0, 0.0, 1.0),
                                "spine": {"side": 0.0}}),
        (5.80, {"rhand": (0.74, 0.02, 1.22), "relbow": (0.0, -1.0, -0.3), "rpalm": (0.0, 1.0, 0.0)}),
        (5.95, {"lhand": (-0.04, 0.16, 1.53), "lelbow": (-0.5, 0.5, -0.8), "lpalm": (0.0, -1.0, 0.0),
                "spine": {"twist": 0.0, "bend": 4.0, "side": 0.0}}),
        (6.30, {"rhand": (0.62, -0.30, 1.18), "relbow": (0.3, -0.9, -0.3), "rpalm": (0.0, -1.0, 0.0)}),
        (FREESTYLE_AT["blind"], {"rhand": (0.10, -0.50, 1.08), "relbow": (0.6, -0.6, -0.4), "rpalm": (0.0, -1.0, 0.0),
                                 "spine": {"twist": 10.0}}),
        (7.50, {"rhand": (0.08, -0.49, 1.08)}),
        (8.40, {"hips": {"drop": 0.0, "shift": (0.0, 0.0), "yaw": 0.0, "lean": 0.0},
                "spine": {"twist": 0.0, "bend": 0.0, "side": 0.0}, "rfoot": "idle", "lfoot": "idle",
                "rhand": (0.28, 0.20, 0.98), "relbow": (0.6, -0.6, -0.6), "rpalm": PALM_IN_R,
                "lhand": "idle", "lelbow": None, "lpalm": PALM_IN_L}),
    ],
}
THROWS["freestyle"] = FREESTYLE


def B(r, f, u):
    return Vector((-r, -f, u))

def subtree(info, n):
    out = [n]
    for c in info.children[n]:
        out += subtree(info, c)
    return out


def rotate(info, T, n, Q):
    for x in subtree(info, n):
        T[x] = Q @ T[x]


def heads(info, T, h):
    out = {info.root: h.copy()}
    for n in info.order[1:]:
        p = info.parent[n]
        D = T[p] @ info.rest3[p].inverted()
        out[n] = out[p] + D @ (info.head[n] - info.head[p])
    return out


def direction(T, n):
    return T[n].col[1].normalized()


def aim(info, T, n, d):
    d = d.normalized()
    rotate(info, T, n, direction(T, n).rotation_difference(d).to_matrix())


def two_bone(info, T, h, upper, lower, target, pole, hinge=None):
    hd = heads(info, T, h)
    a = hd[upper]
    l1, l2 = info.length[upper], info.length[lower]
    to = target - a
    dist = min(max(to.length, abs(l1 - l2) + 1e-3), l1 + l2 - 1e-3)
    to_n = to.normalized()
    cos_a = (l1 * l1 + dist * dist - l2 * l2) / (2 * l1 * dist)
    ang = math.acos(max(-1.0, min(1.0, cos_a)))
    side = (pole - to_n * pole.dot(to_n))
    if side.length < 1e-6:
        side = Vector((0, 0, 1)) - to_n * to_n.z
    side.normalize()
    d1 = to_n * math.cos(ang) + side * math.sin(ang)
    aim(info, T, upper, d1)
    if hinge is not None:
        want = side.cross(to_n)
        have = T[upper] @ hinge
        have = have - d1 * have.dot(d1)
        want = want - d1 * want.dot(d1)
        if want.length > 1e-4 and have.length > 1e-4:
            want.normalize()
            have.normalize()
            w = min(1.0, max(0.0, (d1.z + 0.3) / 0.6))
            w = w * w * (3 - 2 * w)
            rotate(info, T, upper, Matrix.Rotation(w * math.atan2(have.cross(want).dot(d1), have.dot(want)), 3, d1))
    hd = heads(info, T, h)
    aim(info, T, lower, target - hd[lower])

def lerp(a, b, s):
    if isinstance(a, (tuple, list)):
        return tuple(lerp(x, y, s) for x, y in zip(a, b))
    if isinstance(a, dict):
        return {k: lerp(a[k], b[k], s) for k in a}
    return a + (b - a) * s


def ease(s):
    return s * s * (3 - 2 * s)


def tangent(p, n, dt):
    if p is None or n is None:
        return None
    if isinstance(p, (tuple, list)):
        return tuple(tangent(x, y, dt) for x, y in zip(p, n))
    if isinstance(p, dict):
        return {k: tangent(p[k], n[k], dt) for k in p}
    return (n - p) / dt


def hermite(a, b, ma, mb, s, dt):
    if isinstance(a, (tuple, list)):
        return tuple(hermite(a[i], b[i], ma[i] if ma else None, mb[i] if mb else None, s, dt) for i in range(len(a)))
    if isinstance(a, dict):
        return {k: hermite(a[k], b[k], ma[k] if ma else None, mb[k] if mb else None, s, dt) for k in a}
    s2, s3 = s * s, s * s * s
    return (2 * s3 - 3 * s2 + 1) * a + (3 * s2 - 2 * s3) * b \
        + ((s3 - 2 * s2 + s) * ma * dt if ma is not None else 0.0) + ((s3 - s2) * mb * dt if mb is not None else 0.0)


def resolve(base_ctrl, keys):
    out = []
    cur = dict(base_ctrl)
    for t, k in keys:
        cur = dict(cur)
        for name, v in k.items():
            if v == "idle":
                cur[name] = base_ctrl[name]
            elif v is None:
                cur[name] = base_ctrl.get(name)
            elif isinstance(v, dict):
                d = dict(cur.get(name) or {})
                d.update(v)
                cur[name] = d
            else:
                cur[name] = v
        out.append((t, cur))
    return out


def build(info, idle_pose, spec):
    T0, h0 = idle_pose
    T0 = {n: m.copy() for n, m in T0.items()}
    hd0 = heads(info, T0, h0)
    origin = Vector((h0.x, h0.y, 0.0))
    k = h0.z / 1.0

    def P(c):
        r, f, u = c
        return origin + B(r * k, f * k, u * k)

    def body_of(v):
        d = v - origin
        return (-d.x / k, -d.y / k, d.z / k)

    feet0 = {s: hd0[LEG[s][2]] for s in "rl"}
    hands0 = {s: hd0[ARM[s][2]] for s in "rl"}
    base_ctrl = {
        "hips": {"drop": 0.0, "shift": (0.0, 0.0), "yaw": 0.0, "lean": 0.0},
        "spine": {"twist": 0.0, "bend": 0.0, "side": 0.0},
        "rfoot": body_of(feet0["r"]), "lfoot": body_of(feet0["l"]),
        "rhand": body_of(hands0["r"]), "lhand": body_of(hands0["l"]),
        "relbow": None, "lelbow": None,
        "ryaw": 0.0, "lyaw": 0.0, "rwrist": 0.0, "lwrist": 0.0, "rpalm": None, "lpalm": None,
        "rside": 0.0, "lside": 0.0,
    }
    keys = resolve(base_ctrl, spec["keys"])
    for i, (t, c) in enumerate(keys):
        for s in "rl":
            f = c[s + "foot"]
            if f[2] is None:
                c[s + "foot"] = (f[0], f[1], base_ctrl[s + "foot"][2])
    palms = palm_axes(info, T0)
    hinges = arm_hinges(info, T0, h0) if spec.get("hinge_arms") else None
    poses = []
    t_end = keys[-1][0]
    through = spec.get("through", ())

    def rate(i, name):
        if 0 < i < len(keys) - 1 and any(abs(keys[i][0] - x) < 1e-6 for x in through):
            return tangent(keys[i - 1][1][name], keys[i + 1][1][name], keys[i + 1][0] - keys[i - 1][0])
        return None

    n = int(round(t_end * FPS)) + 1
    for fi in range(n):
        t = fi / FPS
        j = max(i for i, (kt, _) in enumerate(keys) if kt <= t + 1e-9)
        if j == len(keys) - 1:
            c = keys[j][1]
        else:
            (ta, ca), (tb, cb) = keys[j], keys[j + 1]
            s = (t - ta) / (tb - ta)
            c = {}
            for name in ca:
                a, b = ca[name], cb[name]
                if a is None or b is None:
                    c[name] = b if ease(s) >= 0.5 else a
                else:
                    c[name] = hermite(a, b, rate(j, name), rate(j + 1, name), s, tb - ta)
        poses.append(pose(info, T0, h0, c, P, palms, hinges))
    return poses


def arm_hinges(info, T0, h0):
    hd = heads(info, T0, h0)
    out = {}
    for s in "rl":
        up_b, lo_b, hand_b = ARM[s]
        n = (hd[lo_b] - hd[up_b]).normalized().cross((hd[hand_b] - hd[lo_b]).normalized())
        if n.length < 0.05:
            n = T0[up_b].col[0]
        out[s] = T0[up_b].inverted() @ n.normalized()
    return out


def palm_axes(info, T0):
    out = {}
    for s, inward in (("r", B(-1, 0, 0)), ("l", B(1, 0, 0))):
        hb = ARM[s][2]
        y = direction(T0, hb)
        n = (inward - y * inward.dot(y)).normalized()
        out[s] = T0[hb].inverted() @ n
    return out


def pose(info, T0, h0, c, P, palms=None, hinges=None):
    T = {n: m.copy() for n, m in T0.items()}
    hp = c["hips"]
    up = Vector((0, 0, 1))
    h = h0 + B(hp["shift"][0], hp["shift"][1], -hp["drop"])
    Q = Matrix.Rotation(math.radians(-hp["yaw"]), 3, up)
    rotate(info, T, info.root, Q)
    right = B(1, 0, 0)
    fwd = B(0, 1, 0)
    rotate(info, T, info.root, Matrix.Rotation(math.radians(hp["lean"]), 3, Q @ right * -1.0))
    sp = c["spine"]
    for n in SPINE:
        axis = direction(T, n)
        rotate(info, T, n, Matrix.Rotation(math.radians(-sp["twist"] / 3), 3, axis))
        rotate(info, T, n, Matrix.Rotation(math.radians(sp["bend"] / 3), 3, (Q @ right) * -1.0))
        rotate(info, T, n, Matrix.Rotation(math.radians(sp["side"] / 3), 3, Q @ fwd))
    for n in ("Neck1", "Head"):
        if n in T:
            T[n] = T0[n].copy()
    for s in "rl":
        up_b, lo_b, hand_b = ARM[s]
        tgt = P(c[s + "hand"])
        pole = c[s + "elbow"]
        if pole is not None:
            pole_v = B(*pole)
        else:
            hd = heads(info, T, h)
            pole_v = hd[lo_b] - (hd[up_b] + hd[hand_b]) * 0.5
        two_bone(info, T, h, up_b, lo_b, tgt, pole_v, hinges[s] if hinges else None)
        aim(info, T, hand_b, direction(T, lo_b))
        pv = c.get(s + "palm")
        side = c.get(s + "side") or 0.0
        if pv is not None and palms is not None:
            ax = direction(T, lo_b)
            want = B(*pv)
            on_edge = up.cross(ax)
            if side > 0.0 and on_edge.length > 0.3:
                want = want.normalized().lerp(on_edge.normalized(), side)
            want = want - ax * want.dot(ax)
            have = T[hand_b] @ palms[s]
            have = have - ax * have.dot(ax)
            if want.length > 1e-4 and have.length > 1e-4:
                want.normalize()
                have.normalize()
                ang = math.atan2(have.cross(want).dot(ax), have.dot(want))
                rotate(info, T, lo_b, Matrix.Rotation(ang, 3, ax))
        w = c.get(s + "wrist") or 0.0
        if w:
            rotate(info, T, hand_b, Matrix.Rotation(math.radians(-w), 3, up))
    for s in "rl":
        up_b, lo_b, foot_b = LEG[s]
        tgt = P(c[s + "foot"])
        foot_T0 = T0[foot_b]
        fy = c.get(s + "yaw") or 0.0
        Fy = Matrix.Rotation(math.radians(-fy), 3, up)
        two_bone(info, T, h, up_b, lo_b, tgt, (Fy @ fwd) if fy else (Q @ fwd))
        R = (foot_T0 @ T[foot_b].inverted())
        rotate(info, T, foot_b, R)
        if fy:
            rotate(info, T, foot_b, Fy)
    return T, h
