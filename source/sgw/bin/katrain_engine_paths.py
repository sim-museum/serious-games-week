# SPDX-License-Identifier: MPL-2.0
# This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
# distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
import glob
import json
import os
import sys

kd = os.path.abspath(sys.argv[1])
cpu = os.path.join(os.path.dirname(kd), "katago-cpu", "katago")
gpu = next((p for p in (os.path.join(kd, "katago.AppDir", "AppRun"), os.path.join(kd, "katago")) if os.path.exists(p)), None)


def opencl_devices():
    import ctypes
    try:
        cl = ctypes.CDLL("libOpenCL.so.1")
    except OSError:
        return 0
    n = ctypes.c_uint(0)
    if cl.clGetPlatformIDs(0, None, ctypes.byref(n)) != 0 or n.value == 0:
        return 0
    plats = (ctypes.c_void_p * n.value)()
    cl.clGetPlatformIDs(n.value, plats, None)
    total = 0
    for p in plats:
        d = ctypes.c_uint(0)
        if cl.clGetDeviceIDs(ctypes.c_void_p(p), ctypes.c_ulonglong(0xFFFFFFFF), 0, None, ctypes.byref(d)) == 0:
            total += d.value
    return total


opencl = opencl_devices() > 0
kg = gpu if (opencl and gpu) or not os.path.exists(cpu) else cpu
ours = {p for p in (cpu, gpu, os.path.join(kd, "katago"), os.path.join(kd, "katago.AppDir", "AppRun")) if p}

want = {"katago": kg, "model": os.path.join(kd, "main_model.bin.gz"),
        "humanlike_model": os.path.join(kd, "b18c384nbt-humanv0.bin.gz"),
        "config": os.path.join(kd, "analysis_example.cfg")}
cfg = os.path.expanduser("~/.katrain/config.json")
first = not os.path.exists(cfg)
if first:
    os.makedirs(os.path.dirname(cfg), exist_ok=True)
    with open(os.path.join("katrain", "config.json")) as f:
        c0 = json.load(f)
    with open(cfg, "w") as f:
        json.dump(c0, f, indent=4)
with open(cfg) as f:
    c = json.load(f)
eng = c.setdefault("engine", {})
changed = []
if first:
    for key in ("model", "humanlike_model", "config"):
        eng[key] = want[key]
        changed.append(key)
for key, path in want.items():
    cur = eng.get(key, "")
    broken = not cur or not os.path.exists(os.path.expanduser(cur)) or "/.mount_" in cur
    wrong_build = key == "katago" and cur in ours and cur != kg
    if broken or wrong_build:
        eng[key] = path
        changed.append(key)
if changed:
    tmp = cfg + ".sgw-tmp"
    with open(tmp, "w") as f:
        json.dump(c, f, indent=4)
    os.replace(tmp, cfg)
    print("KaTrain:", ", ".join(changed), "set (KataGo:", "OpenCL" if kg == gpu else "CPU", "build)")
