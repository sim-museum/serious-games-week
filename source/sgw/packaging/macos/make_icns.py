#!/usr/bin/env python3
# SPDX-License-Identifier: MPL-2.0
# This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
# distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
# BUILD: python3 packaging/macos/make_icns.py <folder with sgw-16.png ... sgw-512.png> <out.icns>
import os
import struct
import sys

ENTRIES = [("icp4", 16), ("icp5", 32), ("icp6", 64), ("ic07", 128), ("ic08", 256), ("ic09", 512),
           ("ic11", 32), ("ic12", 64), ("ic13", 256), ("ic14", 512)]


def main():
    src, out = sys.argv[1], sys.argv[2]
    body = b""
    for kind, px in ENTRIES:
        p = os.path.join(src, "sgw-%d.png" % px)
        if not os.path.isfile(p):
            continue
        data = open(p, "rb").read()
        if data[:8] != b"\x89PNG\r\n\x1a\n":
            sys.exit("%s is not a PNG" % p)
        body += kind.encode() + struct.pack(">I", 8 + len(data)) + data
    if not body:
        sys.exit("no icon pictures in %s" % src)
    open(out, "wb").write(b"icns" + struct.pack(">I", 8 + len(body)) + body)
    print("%s: %d bytes" % (out, 8 + len(body)))


if __name__ == "__main__":
    main()
