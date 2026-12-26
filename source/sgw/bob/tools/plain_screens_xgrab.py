#!/usr/bin/env python3
# SPDX-License-Identifier: MPL-2.0
# This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
# distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
import ctypes as C, os, sys
from PIL import Image

X = C.CDLL("libX11.so.6")
X.XOpenDisplay.restype = C.c_void_p
X.XDefaultRootWindow.restype = C.c_ulong
X.XDefaultRootWindow.argtypes = [C.c_void_p]
X.XQueryTree.argtypes = [C.c_void_p, C.c_ulong, C.POINTER(C.c_ulong), C.POINTER(C.c_ulong), C.POINTER(C.POINTER(C.c_ulong)), C.POINTER(C.c_uint)]
X.XFetchName.argtypes = [C.c_void_p, C.c_ulong, C.POINTER(C.c_char_p)]


class Attr(C.Structure):
    _fields_ = [("x", C.c_int), ("y", C.c_int), ("width", C.c_int), ("height", C.c_int), ("border_width", C.c_int),
                ("depth", C.c_int), ("visual", C.c_void_p), ("root", C.c_ulong), ("class_", C.c_int),
                ("bit_gravity", C.c_int), ("win_gravity", C.c_int), ("backing_store", C.c_int),
                ("backing_planes", C.c_ulong), ("backing_pixel", C.c_ulong), ("save_under", C.c_int),
                ("colormap", C.c_ulong), ("map_installed", C.c_int), ("map_state", C.c_int),
                ("all_event_masks", C.c_long), ("your_event_mask", C.c_long), ("do_not_propagate_mask", C.c_long),
                ("override_redirect", C.c_int), ("screen", C.c_void_p)]


class XImage(C.Structure):
    _fields_ = [("width", C.c_int), ("height", C.c_int), ("xoffset", C.c_int), ("format", C.c_int),
                ("data", C.POINTER(C.c_ubyte)), ("byte_order", C.c_int), ("bitmap_unit", C.c_int),
                ("bitmap_bit_order", C.c_int), ("bitmap_pad", C.c_int), ("depth", C.c_int),
                ("bytes_per_line", C.c_int), ("bits_per_pixel", C.c_int)]


X.XGetWindowAttributes.argtypes = [C.c_void_p, C.c_ulong, C.POINTER(Attr)]
X.XGetImage.restype = C.POINTER(XImage)
X.XGetImage.argtypes = [C.c_void_p, C.c_ulong, C.c_int, C.c_int, C.c_uint, C.c_uint, C.c_ulong, C.c_int]


def main():
    out, want = sys.argv[1], (sys.argv[2] if len(sys.argv) > 2 else "")
    d = X.XOpenDisplay(None)
    if not d:
        sys.exit("no display")
    root = X.XDefaultRootWindow(d)
    r, p, n = C.c_ulong(), C.c_ulong(), C.c_uint()
    kids = C.POINTER(C.c_ulong)()
    X.XQueryTree(d, root, C.byref(r), C.byref(p), C.byref(kids), C.byref(n))
    best = None
    for i in range(n.value):
        w = kids[i]
        a = Attr()
        if not X.XGetWindowAttributes(d, w, C.byref(a)) or a.map_state != 2 or a.width < 50 or a.height < 50:
            continue
        nm = C.c_char_p()
        X.XFetchName(d, w, C.byref(nm))
        name = (nm.value or b"").decode("utf-8", "replace")
        if want and want not in name:
            continue
        if best is None or a.width * a.height > best[1] * best[2]:
            best = (w, a.width, a.height, name)
    if not best:
        sys.exit("no window")
    w, wd, ht, name = best
    img = X.XGetImage(d, w, 0, 0, wd, ht, 0xFFFFFFFF, 2)
    if not img:
        sys.exit("XGetImage failed")
    im = img.contents
    raw = C.string_at(im.data, im.bytes_per_line * im.height)
    Image.frombuffer("RGB", (im.width, im.height), raw, "raw", "BGRX", im.bytes_per_line, 1).save(out)
    print(f"{out}: {wd}x{ht} '{name}'")


main()
