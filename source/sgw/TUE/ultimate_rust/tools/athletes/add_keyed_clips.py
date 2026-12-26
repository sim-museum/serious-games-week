# SPDX-License-Identifier: MPL-2.0
# Copyright 2026 The Vancouver Ultimate Authors
#
# This Source Code Form is subject to the terms of the Mozilla Public
# License, v. 2.0. If a copy of the MPL was not distributed with this
# file, You can obtain one at https://mozilla.org/MPL/2.0/.

import json
import math
import os
import struct
import sys

import bpy
from mathutils import Quaternion

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import keyed_throws

FPS = keyed_throws.FPS


class RigInfo:

    def __init__(self, rig):
        self.rig = rig
        bones = rig.data.bones
        self.rest = {b.name: b.matrix_local.copy() for b in bones}
        self.rest3 = {n: m.to_3x3() for n, m in self.rest.items()}
        self.head = {b.name: b.head_local.copy() for b in bones}
        self.length = {b.name: b.length for b in bones}
        self.parent = {b.name: (b.parent.name if b.parent else None) for b in bones}
        self.children = {b.name: [c.name for c in b.children] for b in bones}
        self.order = []
        stack = [b.name for b in bones if b.parent is None]
        while stack:
            n = stack.pop(0)
            self.order.append(n)
            stack.extend(self.children[n])
        self.root = self.order[0]


def write_action(info, name, poses):
    rig = info.rig
    for pb in rig.pose.bones:
        pb.rotation_mode = "QUATERNION"
    keys = {n: [] for n in info.order}
    hips_loc = []
    for T, h in poses:
        for n in info.order:
            rb = info.rest3[n]
            p = info.parent[n]
            if p is None:
                q = (rb.inverted() @ T[n]).to_quaternion()
            else:
                q = (rb.inverted() @ info.rest3[p] @ T[p].inverted() @ T[n]).to_quaternion()
            prev = keys[n][-1] if keys[n] else None
            if prev is not None and prev.dot(q) < 0:
                q = -q
            keys[n].append(q)
        r = info.root
        hips_loc.append(info.rest3[r].inverted() @ (h - info.rest[r].translation))
    act = bpy.data.actions.new(name)
    rig.animation_data_create()
    rig.animation_data.action = act
    n_frames = len(poses)

    def curve(path, idx, values):
        fc = act.fcurve_ensure_for_datablock(rig, path, index=idx)
        fc.keyframe_points.add(n_frames)
        co = []
        for i, v in enumerate(values):
            co += [i + 1, v]
        fc.keyframe_points.foreach_set("co", co)
        fc.update()

    for n in info.order:
        path = f'pose.bones["{n}"].rotation_quaternion'
        for i in range(4):
            curve(path, i, [q[i] for q in keys[n]])
    for i in range(3):
        curve(f'pose.bones["{info.root}"].location', i, [v[i] for v in hips_loc])
    track = rig.animation_data.nla_tracks.new()
    track.name = name
    track.strips.new(name, 1, act)
    rig.animation_data.action = None

def read_glb(path):
    data = open(path, "rb").read()
    magic, _, total = struct.unpack_from("<III", data, 0)
    assert magic == 0x46546C67, path
    off, doc, binary = 12, None, b""
    while off < total:
        ln, kind = struct.unpack_from("<II", data, off)
        chunk = data[off + 8:off + 8 + ln]
        if kind == 0x4E4F534A:
            doc = json.loads(chunk.decode("utf-8"))
        elif kind == 0x004E4942:
            binary = bytes(chunk)
        off += 8 + ln
    return doc, binary


def write_glb(path, doc, binary):
    js = json.dumps(doc, separators=(",", ":")).encode("utf-8")
    js += b" " * (-len(js) % 4)
    binary += b"\0" * (-len(binary) % 4)
    doc_len = 12 + 8 + len(js) + 8 + len(binary)
    with open(path, "wb") as f:
        f.write(struct.pack("<III", 0x46546C67, 2, doc_len))
        f.write(struct.pack("<II", len(js), 0x4E4F534A) + js)
        f.write(struct.pack("<II", len(binary), 0x004E4942) + binary)


COMP = {5126: ("f", 4), 5123: ("H", 2), 5125: ("I", 4), 5121: ("B", 1), 5120: ("b", 1), 5122: ("h", 2)}
NCOMP = {"SCALAR": 1, "VEC2": 2, "VEC3": 3, "VEC4": 4, "MAT4": 16}


def accessor_values(doc, binary, i):
    a = doc["accessors"][i]
    bv = doc["bufferViews"][a["bufferView"]]
    fmt, size = COMP[a["componentType"]]
    n = NCOMP[a["type"]]
    stride = bv.get("byteStride", size * n)
    base = bv.get("byteOffset", 0) + a.get("byteOffset", 0)
    return [struct.unpack_from("<" + fmt * n, binary, base + k * stride) for k in range(a["count"])]


def compact(doc, binary):
    used_acc = set()
    for m in doc.get("meshes", []):
        for p in m["primitives"]:
            used_acc.update(p.get("attributes", {}).values())
            if "indices" in p:
                used_acc.add(p["indices"])
            for t in p.get("targets", []):
                used_acc.update(t.values())
    for s in doc.get("skins", []):
        if "inverseBindMatrices" in s:
            used_acc.add(s["inverseBindMatrices"])
    for an in doc.get("animations", []):
        for sm in an["samplers"]:
            used_acc.update((sm["input"], sm["output"]))
    acc_map = {}
    accessors = []
    for i, a in enumerate(doc.get("accessors", [])):
        if i in used_acc:
            acc_map[i] = len(accessors)
            accessors.append(a)
    used_bv = {a["bufferView"] for a in accessors if "bufferView" in a}
    used_bv.update(im["bufferView"] for im in doc.get("images", []) if "bufferView" in im)
    bv_map = {}
    views = []
    out = bytearray()
    for i, bv in enumerate(doc.get("bufferViews", [])):
        if i not in used_bv:
            continue
        bv = dict(bv)
        start = bv.get("byteOffset", 0)
        chunk = binary[start:start + bv["byteLength"]]
        out += b"\0" * (-len(out) % 4)
        bv["byteOffset"] = len(out)
        out += chunk
        bv_map[i] = len(views)
        views.append(bv)
    for a in accessors:
        if "bufferView" in a:
            a["bufferView"] = bv_map[a["bufferView"]]
    for im in doc.get("images", []):
        if "bufferView" in im:
            im["bufferView"] = bv_map[im["bufferView"]]
    for m in doc.get("meshes", []):
        for p in m["primitives"]:
            p["attributes"] = {k: acc_map[v] for k, v in p.get("attributes", {}).items()}
            if "indices" in p:
                p["indices"] = acc_map[p["indices"]]
            if "targets" in p:
                p["targets"] = [{k: acc_map[v] for k, v in t.items()} for t in p["targets"]]
    for s in doc.get("skins", []):
        if "inverseBindMatrices" in s:
            s["inverseBindMatrices"] = acc_map[s["inverseBindMatrices"]]
    for an in doc.get("animations", []):
        for sm in an["samplers"]:
            sm["input"], sm["output"] = acc_map[sm["input"]], acc_map[sm["output"]]
    doc["accessors"] = accessors
    doc["bufferViews"] = views
    doc["buffers"][0]["byteLength"] = len(out)
    return doc, bytes(out)


def splice(orig, new, names):
    doc, binary = read_glb(orig)
    ndoc, nbin = read_glb(new)
    by_name = {nd.get("name"): i for i, nd in enumerate(doc["nodes"])}
    worst = 0.0
    doc["animations"] = [a for a in doc.get("animations", []) if a["name"] not in names]
    binary = bytearray(binary)
    for an in ndoc.get("animations", []):
        if an["name"] not in names:
            continue
        samplers, channels = [], []
        for ch in an["channels"]:
            tn = ndoc["nodes"][ch["target"]["node"]]
            oi = by_name.get(tn.get("name"))
            if oi is None:
                continue
            on = doc["nodes"][oi]
            for key, dflt in (("translation", [0, 0, 0]), ("rotation", [0, 0, 0, 1])):
                a, b = tn.get(key, dflt), on.get(key, dflt)
                worst = max(worst, max(abs(x - y) for x, y in zip(a, b)))
            sm = an["samplers"][ch["sampler"]]
            new_sm = dict(sm)
            for io in ("input", "output"):
                acc = dict(ndoc["accessors"][sm[io]])
                bv = dict(ndoc["bufferViews"][acc["bufferView"]])
                start = bv.get("byteOffset", 0)
                chunk = nbin[start:start + bv["byteLength"]]
                binary += b"\0" * (-len(binary) % 4)
                bv["byteOffset"] = len(binary)
                bv["buffer"] = 0
                binary += chunk
                doc["bufferViews"].append(bv)
                acc["bufferView"] = len(doc["bufferViews"]) - 1
                doc["accessors"].append(acc)
                new_sm[io] = len(doc["accessors"]) - 1
            samplers.append(new_sm)
            channels.append({"sampler": len(samplers) - 1, "target": {"node": oi, "path": ch["target"]["path"]}})
        doc["animations"].append({"name": an["name"], "channels": channels, "samplers": samplers})
    doc["buffers"][0]["byteLength"] = len(binary)
    doc, binary = compact(doc, bytes(binary))
    return doc, binary, worst


def compare(orig, new, names):
    doc, binary = read_glb(orig)
    ndoc, nbin = read_glb(new)
    out = {}
    for name in names:
        a = next((x for x in doc.get("animations", []) if x["name"] == name), None)
        b = next((x for x in ndoc.get("animations", []) if x["name"] == name), None)
        if a is None or b is None:
            out[name] = None
            continue

        def rots(d, bi, an):
            r = {}
            for ch in an["channels"]:
                if ch["target"]["path"] == "rotation":
                    sm = an["samplers"][ch["sampler"]]
                    r[d["nodes"][ch["target"]["node"]].get("name")] = accessor_values(d, bi, sm["output"])
            return r
        ra, rb = rots(doc, binary, a), rots(ndoc, nbin, b)
        worst = 0.0
        for n, qa in ra.items():
            qb = rb.get(n)
            if qb is None:
                continue
            for x, y in zip(qa, qb):
                d = abs(sum(i * j for i, j in zip(x, y)))
                worst = max(worst, math.degrees(2 * math.acos(min(1.0, d))))
        frames = (len(next(iter(ra.values()))), len(next(iter(rb.values()))))
        out[name] = (worst, frames)
    return out

def key_variant(path, names, tmp):
    bpy.ops.wm.read_factory_settings(use_empty=True)
    scene = bpy.context.scene
    scene.render.fps = FPS
    scene.render.fps_base = 1.0
    bpy.ops.import_scene.gltf(filepath=path, bone_heuristic="BLENDER")
    rig = next(o for o in scene.objects if o.type == "ARMATURE")
    info = RigInfo(rig)
    idle = bpy.data.actions.get("idle") or next(a for a in bpy.data.actions if a.name.startswith("idle"))
    rig.animation_data_create()
    for t in list(rig.animation_data.nla_tracks):
        rig.animation_data.nla_tracks.remove(t)
    rig.animation_data.action = idle
    if hasattr(rig.animation_data, "action_slot") and idle.slots:
        rig.animation_data.action_slot = idle.slots[0]
    scene.frame_set(int(idle.frame_range[0]))
    T0 = {pb.name: pb.matrix.to_3x3() for pb in rig.pose.bones}
    h0 = rig.pose.bones[info.root].head.copy()
    rig.animation_data.action = None
    for pb in rig.pose.bones:
        pb.rotation_mode = "QUATERNION"
        pb.rotation_quaternion = Quaternion()
        pb.location = (0, 0, 0)
    for a in list(bpy.data.actions):
        bpy.data.actions.remove(a)
    lengths = {}
    for name in names:
        poses = keyed_throws.build(info, (T0, h0), keyed_throws.THROWS[name])
        write_action(info, name, poses)
        lengths[name] = len(poses) / FPS
    bpy.ops.export_scene.gltf(filepath=tmp, export_format="GLB", export_animation_mode="NLA_TRACKS",
                              export_apply=False, export_yup=True, export_image_format="NONE")
    return lengths


def main():
    argv = sys.argv[sys.argv.index("--") + 1:]
    check = "--check" in argv
    only = next((a.split("=", 1)[1].split(",") for a in argv if a.startswith("--only=")), None)
    argv = [a for a in argv if not a.startswith("--")]
    players, names = os.path.abspath(argv[0]), argv[1:]
    meta_path = os.path.join(players, "clips.json")
    meta = json.load(open(meta_path))
    variants = only or meta["variants"]
    tmp_dir = os.path.join(os.path.expanduser("~/sgw/out/ult-throws"), "glb_tmp")
    os.makedirs(tmp_dir, exist_ok=True)
    lengths = {}
    for v in variants:
        path = os.path.join(players, f"athlete_{v}.glb")
        tmp = os.path.join(tmp_dir, f"athlete_{v}.glb")
        lengths = key_variant(path, names, tmp)
        if check:
            for name, r in compare(path, tmp, names).items():
                print(f"CHECK {v} {name}: " + ("absent" if r is None else
                      f"max rotation difference {r[0]:.3f} deg, frames {r[1][0]} vs {r[1][1]}"))
            continue
        doc, binary, worst = splice(path, tmp, names)
        write_glb(path, doc, binary)
        print(f"SPLICED {v}: {', '.join(names)} (skeleton round trip within {worst:.2e})")
    if check:
        return
    for name in names:
        spec = keyed_throws.THROWS[name]
        old = meta["clips"].get(name, {})
        meta["clips"][name] = {"loop": False, "length": lengths[name],
                               "velocity": old.get("velocity") or json.loads(json.dumps(meta["clips"]["hammer"]["velocity"])),
                               "release": spec["release"], "source": "keyed (keyed_throws.py)"}
    json.dump(meta, open(meta_path, "w"), indent=1)
    print("clips.json:", {n: (round(lengths[n], 3), keyed_throws.THROWS[n]["release"]) for n in names})


main()
