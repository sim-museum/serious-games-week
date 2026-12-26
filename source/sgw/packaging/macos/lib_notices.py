#!/usr/bin/env python3
# SPDX-License-Identifier: MPL-2.0
# This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
# distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
# BUILD: python3 packaging/macos/lib_notices.py <brew> <SUN/libs> <SUN/doc/third-party>   (build_macos.sh stage)
import json
import os
import shutil
import subprocess
import sys


def main():
    brew, libs, out = sys.argv[1], sys.argv[2], sys.argv[3]
    os.makedirs(out, exist_ok=True)
    cellar = subprocess.run([brew, "--cellar"], capture_output=True, text=True, check=True).stdout.strip()
    kegs = {}
    for name in sorted(os.listdir(libs)):
        if not name.endswith(".dylib"):
            continue
        hit = None
        for keg in sorted(os.listdir(cellar)):
            for ver in sorted(os.listdir(os.path.join(cellar, keg))):
                if os.path.exists(os.path.join(cellar, keg, ver, "lib", name)):
                    hit = (keg, ver)
        if hit:
            kegs.setdefault(hit, []).append(name)
        else:
            kegs.setdefault(("unknown", ""), []).append(name)
    lines = ["The libraries in SUN/libs (copied from Homebrew when this release was built on a Mac, unchanged).",
             "Each is under its own licence; the licence files are beside this file (<name>-<file>). The LGPL and MPL",
             "libraries' complete source is the upstream source at the version named, from the place named (the written",
             "offer in source/README.txt covers them).", ""]
    for (keg, ver), names in sorted(kegs.items()):
        info = {}
        if keg != "unknown":
            r = subprocess.run([brew, "info", "--json=v2", keg], capture_output=True, text=True)
            if r.returncode == 0:
                f = json.loads(r.stdout).get("formulae") or [{}]
                info = f[0]
            for fn in sorted(os.listdir(os.path.join(cellar, keg, ver))):
                if fn.upper().startswith(("LICENSE", "LICENCE", "COPYING", "NOTICE", "AUTHORS")):
                    src = os.path.join(cellar, keg, ver, fn)
                    if os.path.isfile(src):
                        shutil.copyfile(src, os.path.join(out, "%s-%s%s" % (keg, fn, "" if "." in fn else ".txt")))
        url = ((info.get("urls") or {}).get("stable") or {}).get("url", "")
        lines.append("  %s %s  licence %s" % (keg, ver, info.get("license") or "see its files here"))
        if url:
            lines.append("      source: %s" % url)
        lines.append("      files: %s" % ", ".join(names))
    open(os.path.join(out, "README.txt"), "w").write("\n".join(lines) + "\n")
    print("%s/README.txt: %d libraries from %d packages" % (out, sum(len(v) for v in kegs.values()), len(kegs)))


if __name__ == "__main__":
    main()
