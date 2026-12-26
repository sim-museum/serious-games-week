# SPDX-License-Identifier: MPL-2.0
# Copyright 2026 The Vancouver Ultimate Authors
#
# This Source Code Form is subject to the terms of the Mozilla Public
# License, v. 2.0. If a copy of the MPL was not distributed with this
# file, You can obtain one at https://mozilla.org/MPL/2.0/.

import math
import os
import sys

import bpy
from mathutils import Vector

argv = sys.argv[sys.argv.index("--") + 1:]
front = "--front" in argv
behind = "--behind" in argv
cam_at = next((a.split("=")[1] for a in argv if a.startswith("--cam=")), "")
argv = [a for a in argv if a not in ("--front", "--behind") and not a.startswith("--cam=")]
glb, out_dir, specs = argv[0], argv[1], argv[2:]
os.makedirs(out_dir, exist_ok=True)
bpy.ops.wm.read_factory_settings(use_empty=True)
bpy.ops.import_scene.gltf(filepath=glb)
scene = bpy.context.scene
rig = next(o for o in scene.objects if o.type == "ARMATURE")
scene.render.engine = "BLENDER_WORKBENCH"
scene.display.shading.light = "STUDIO"
scene.display.shading.color_type = "TEXTURE"
scene.render.resolution_x = 540
scene.render.resolution_y = 720
scene.render.film_transparent = False
world = bpy.data.worlds.new("w")
scene.world = world
cam_data = bpy.data.cameras.new("cam")
cam_data.type = "ORTHO"
cam_data.ortho_scale = 2.6
cam = bpy.data.objects.new("cam", cam_data)
scene.collection.objects.link(cam)
scene.camera = cam
floor = bpy.data.meshes.new("floor")
floor.from_pydata([(-3, -3, 0), (3, -3, 0), (3, 3, 0), (-3, 3, 0)], [], [(0, 1, 2, 3)])
fo = bpy.data.objects.new("floor", floor)
scene.collection.objects.link(fo)
actions = {a.name: a for a in bpy.data.actions}
print("actions:", sorted(actions))
for spec in specs:
    times = None
    if "@" in spec:
        name, _, ts = spec.partition("@")
        times = [float(t) for t in ts.split(",")]
        n = len(times)
    else:
        name, _, n = spec.partition(":")
        n = int(n or 6)
    act = next((a for k, a in actions.items() if k == name or k.startswith(name)), None)
    if act is None:
        print("no action", name)
        continue
    rig.animation_data_create()
    for t in list(rig.animation_data.nla_tracks):
        rig.animation_data.nla_tracks.remove(t)
    rig.animation_data.action = act
    if hasattr(rig.animation_data, "action_slot") and act.slots:
        rig.animation_data.action_slot = act.slots[0]
    f0, f1 = act.frame_range
    for k in range(n):
        f = f0 + times[k] * scene.render.fps if times else f0 + (f1 - f0) * k / max(1, n - 1)
        scene.frame_set(int(round(f)))
        hips = rig.matrix_world @ rig.pose.bones["Hips"].head
        target = Vector((hips.x, hips.y, 0.95))
        if cam_at:
            target = Vector((0.0, -0.4, 0.85))
            cam_data.type = "PERSP"
            cam_data.lens = 45
            cam.location = target + Vector(tuple(float(x) for x in cam_at.split(",")))
            cam.rotation_euler = (target - cam.location).to_track_quat("-Z", "Y").to_euler()
        elif behind:
            target = Vector((0.0, 0.0, 0.95))
            cam.location = target + Vector((0.9, 6, 0.3))
            cam.rotation_euler = (math.radians(90), 0, math.radians(180 - 8.5))
        elif front:
            cam.location = target + Vector((0, -6, 0))
            cam.rotation_euler = (math.radians(90), 0, 0)
        else:
            cam.location = target + Vector((6, 0, 0))
            cam.rotation_euler = (math.radians(90), 0, math.radians(90))
        scene.render.filepath = os.path.join(out_dir, f"{name}_{k}.png")
        bpy.ops.render.render(write_still=True)
        pb = rig.pose.bones
        def w(n):
            v = rig.matrix_world @ pb[n].head
            return "(%+.2f r %+.2f f %.2f u)" % (-v.x, -v.y, v.z)
        print("frame", name, k, "t=%.2f" % ((f - f0) / scene.render.fps), "lfoot", w("LeftFoot"), "rfoot", w("RightFoot"),
              "hips", w("Hips"), "rhand", w("RightHand"), "lhand", w("LeftHand"))
print("rendered")
