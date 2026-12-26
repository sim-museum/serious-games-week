#!/usr/bin/env python3
# SPDX-License-Identifier: MPL-2.0
# This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
# distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
# BUILD: python3 packaging/tools/release_pack.py split|manifest|gate ...   (packaging/build_sgw_release.sh runs it)
"""The release's files (PACK2-1220, PO 12-20: at most 2 GiB a file, the gate is 2,000,000,000 bytes): the game data,
the same bytes for every system, in ONE data file SGW-data-<stamp>.zip (in parts SGW-data-<stamp>-<i>of<n>.zip only
when one would be over the gate), and one file per system that holds the programs: SGW-windows-<stamp>.zip,
SGW-linux-<stamp>.AppImage (SGW-macos-<stamp>.zip later). Every zip holds the one top folder SGW-<stamp>/, so the data
and the Windows zip unzip into one folder; the AppImage finds the data file next to it.

  release_pack.py split --stamp S --win FOLDER --lin APPDIR --out STAGE
      FOLDER: the staged Windows release folder (SGW-<stamp>, build_sgw_windows.sh before its zip stage); APPDIR: the
      staged sgw.AppDir (build_sgw_appimage.sh before its pack stage). Writes, as hard links where it can:
        STAGE/data/SGW-<stamp>/       the data (DATA_RULES below; the layout is the Windows folder's), doc/data/
        STAGE/windows/SGW-<stamp>/    the rest of the Windows folder
        STAGE/linux/sgw.AppDir        the AppDir without the data (LINUX_DATA below); every file it leaves out must be
                                      in the data with the same bytes (the flight sim's drive_c is the exception: the
                                      data has the Windows build's, with its short names: listed, not compared)
  release_pack.py parts --stamp S --out STAGE
      the fallback when one data zip would be too big: STAGE/data split into STAGE/data-<i>/SGW-<stamp>/ by the parts of
      DATA_RULES, each with its doc/data-<i>of<n>/
  release_pack.py manifest --stamp S --pack NAME DIR [--part I --parts N]
      DIR's MANIFEST (sha256, size and path of every file): data gets DATA_STAMP (part 1) and MANIFEST-data.txt (one
      file) or MANIFEST-data-<I>of<N>.txt (parts); any other pack MANIFEST-<NAME>.txt
  release_pack.py gate [--max 150] ZIP...
      the zips that are unzipped into one folder: one top folder SGW-<stamp>/, no path longer than --max characters
      (the top folder included; Windows Explorer stops at 260 with the destination), no file in two zips, no two names
      that differ only in case, no name Windows cannot hold
"""
import argparse
import hashlib
import os
import re
import shutil
import sys
import zipfile

DATA_RULES = [
    ("SAT/", 1),
    ("TUE/assets/", 1),
    ("THU/katago/main_model.bin.gz", 1),
    ("THU/katago/b18c384nbt-humanv0.bin.gz", 1),
    ("THU/katrain-fork/", 1),
    ("WED/kramnikChess/engine/nets/", 1),
    ("WED/INSTALL/", 1),
    ("FRI/", 1),
    ("SUN/drive_c/", 2),
    ("SUN/terrain/", 2),
    ("SUN/SRC/", 2),
]
PARTS = 2

LINUX_DATA = [
    ("usr/share/sgw/SAT/", "SAT/"),
    ("usr/share/sgw/TUE/assets/", "TUE/assets/"),
    ("usr/share/sgw/THU/katago/main_model.bin.gz", "THU/katago/main_model.bin.gz"),
    ("usr/share/sgw/THU/katago/b18c384nbt-humanv0.bin.gz", "THU/katago/b18c384nbt-humanv0.bin.gz"),
    ("usr/share/sgw/THU/katrain-fork/", "THU/katrain-fork/"),
    ("usr/share/sgw/WED/kramnikChess/engine/nets/", "WED/kramnikChess/engine/nets/"),
    ("usr/share/sgw/WED/INSTALL/", "WED/INSTALL/"),
    ("usr/share/sgw/FRI/", "FRI/"),
    ("usr/share/sgw/SUN/bob.AppDir/usr/share/bob/drive_c/", None),
    ("usr/share/sgw/SUN/bob.AppDir/usr/share/bob/terrain/", "SUN/terrain/"),
    ("usr/share/sgw/SUN/bob.AppDir/usr/share/bob/SRC/", "SUN/SRC/"),
]

DATA_DOCS = {
    1: [("doc/katago/LICENSE-KataGo-networks.txt", "LICENSE-KataGo-networks.txt"), ("doc/ultimate/LICENSE-Ultimate", "LICENSE-Ultimate.txt"),
        ("doc/sgw/LICENCE.txt", "LICENCE.txt"), ("doc/sgw/LICENSE.txt", "LICENSE-MPL-2.0.txt")],
    2: [("SUN/doc/bob/LICENSE.md", "LICENSE-BattleOfBritain.md"), ("SUN/doc/bob/NOTICE.txt", "NOTICE-BattleOfBritain.txt")],
}
DATA_README_ONE = """Serious Games Week {stamp}: game data (Sim Racing, Ultimate, Go, Kramnik Chess, Bridge, Combat Flight Sim 1940)

This is not a program. It is the data the programs of Serious Games Week {stamp} read, the same for every system.
Use it with the file for your system from the same download page:
  Ubuntu (Linux):  SGW-linux-{stamp}.AppImage - put SGW-data-{stamp}.zip next to it (do not unzip it) and start the
                   AppImage: its first start unpacks it once into ~/.local/share/sgw/data/{stamp}.
  Windows 10/11:   SGW-windows-{stamp}.zip - right-click each of the two zips, "Extract All...", the same destination
                   folder for both: they fill one folder SGW-{stamp}.
Every file's sha256 is in MANIFEST-data.txt.

Licences of the data: KataGo's networks (THU/katago): LICENSE-KataGo-networks.txt; the Go lessons and problems
(THU/katrain-fork/katrain/learn): their own licence file there; Ultimate (TUE/assets): LICENSE-Ultimate.txt; the
Kramnik Chess and Maia networks (WED): the notices in the system file (doc/chess). The flight sim is a modified version
of Rowan's Battle of Britain (source released by Empire Interactive): its data (SUN) is under the terms of
LICENSE-BattleOfBritain.md (free of charge; it may not be sold); the period terrain (SUN/terrain): its sources and
licences in SUN/terrain/LICENCES and SUN/terrain/ODbL-1.0.txt. The rest: LICENCE.txt.
"""
DATA_README = {
    1: """Serious Games Week {stamp}: game data, part 1 of {n} (the games: Sim Racing, Ultimate, Go, Kramnik Chess, Bridge)

This is not a program. It is the data the programs of Serious Games Week {stamp} read, the same for every system.
Use it with the file for your system from the same download page:
  Ubuntu (Linux):  SGW-linux-{stamp}.AppImage - put every SGW-data-{stamp}-*.zip next to it (do not unzip them) and
                   start the AppImage: its first start unpacks them once into ~/.local/share/sgw/data/{stamp}.
  Windows 10/11:   SGW-windows-{stamp}.zip - right-click each zip (this one, every other SGW-data-{stamp}-*.zip and the
                   Windows one), "Extract All...", the same destination folder for all: they fill one folder SGW-{stamp}.
Every file's sha256 is in MANIFEST-data-<i>of{n}.txt.

Licences of the data in this part: KataGo's networks (THU/katago): LICENSE-KataGo-networks.txt; the Go lessons and
problems (THU/katrain-fork/katrain/learn): their own licence file there; Ultimate (TUE/assets): LICENSE-Ultimate.txt;
the Kramnik Chess and Maia networks (WED): the notices in the system file (doc/chess); the rest: LICENCE.txt.
""",
    2: """Serious Games Week {stamp}: game data, part 2 of {n} (Combat Flight Sim 1940: the flight sim's game data and the period terrain)

This is not a program. Use it with part 1 and the file for your system from the same download page (see part 1's
doc/data-1of{n}/README.txt): Ubuntu: every SGW-data-{stamp}-*.zip next to SGW-linux-{stamp}.AppImage; Windows: every
zip extracted into one folder.

The flight sim is a modified version of Rowan's Battle of Britain (source released by Empire Interactive): its data is
under the terms of LICENSE-BattleOfBritain.md (free of charge; it may not be sold). The period terrain
(SUN/terrain): its sources and licences in SUN/terrain/LICENCES and SUN/terrain/ODbL-1.0.txt.
""",
}


def rel_files(top):
    for root, dirs, files in os.walk(top):
        dirs.sort()
        for d in dirs:
            if os.path.islink(os.path.join(root, d)):
                p = os.path.join(root, d)
                yield os.path.relpath(p, top).replace(os.sep, "/"), p
        for f in sorted(files):
            p = os.path.join(root, f)
            yield os.path.relpath(p, top).replace(os.sep, "/"), p


def part_of(rel):
    for prefix, part in DATA_RULES:
        if rel == prefix or (prefix.endswith("/") and rel.startswith(prefix)):
            return part
    return None


def place(src, dst):
    os.makedirs(os.path.dirname(dst), exist_ok=True)
    if os.path.islink(src):
        os.symlink(os.readlink(src), dst)
        return
    try:
        os.link(src, dst)
    except OSError:
        shutil.copy2(src, dst)


def sha256(p):
    h = hashlib.sha256()
    with open(p, "rb") as f:
        for b in iter(lambda: f.read(1 << 20), b""):
            h.update(b)
    return h.hexdigest()


def split(a):
    top = "SGW-" + a.stamp
    win = os.path.abspath(a.win)
    if not os.path.isfile(os.path.join(win, "sgw-windows.txt")):
        sys.exit("split: %s is not a staged Windows release folder (no sgw-windows.txt)" % win)
    first = open(os.path.join(win, "sgw-windows.txt"), encoding="utf-8", errors="replace").readline().strip()
    if first != a.stamp:
        sys.exit("split: %s is release %s, not %s" % (win, first, a.stamp))
    if os.path.exists(a.out):
        sys.exit("split: %s exists (remove it first)" % a.out)
    sizes = {}
    data = {}
    for rel, p in rel_files(win):
        part = part_of(rel)
        dest = os.path.join(a.out, "data" if part else "windows", top, rel)
        place(p, dest)
        key = "data-%d" % part if part else "windows"
        sizes[key] = sizes.get(key, 0) + os.path.getsize(p)
        if part:
            data[rel.lower()] = (rel, p)
    d = os.path.join(a.out, "data", top, "doc", "data")
    os.makedirs(d, exist_ok=True)
    for part, docs in DATA_DOCS.items():
        for src, name in docs:
            if os.path.isfile(os.path.join(win, src)):
                shutil.copy2(os.path.join(win, src), os.path.join(d, name))
    with open(os.path.join(d, "README.txt"), "w", newline="\r\n") as f:
        f.write(DATA_README_ONE.format(stamp=a.stamp))
    for k in sorted(sizes):
        print("   %-8s %8.1f MB unpacked" % (k, sizes[k] / 1e6))
    if not a.lin:
        return 0
    lin = os.path.abspath(a.lin)
    out = os.path.join(a.out, "linux", "sgw.AppDir")
    left, same, differ, dropped, missing = 0, 0, [], 0, []
    for rel, p in rel_files(lin):
        m = next(((pre, to) for pre, to in LINUX_DATA if rel == pre or (pre.endswith("/") and rel.startswith(pre))), None)
        if m is None:
            place(p, os.path.join(out, rel))
            left += 1
            continue
        pre, to = m
        if to is None:
            dropped += 1
            continue
        want = (to + rel[len(pre):]) if pre.endswith("/") else to
        got = data.get(want.lower())
        if got is None:
            missing.append(want)
        elif os.path.islink(p) or sha256(p) != sha256(got[1]):
            differ.append(want)
        else:
            same += 1
    print("   linux: %d files stay in the AppDir; %d data files left out (the same bytes in the data); %d of the flight sim's "
          "drive_c left out (the data has the Windows build's)" % (left, same, dropped))
    bad = 0
    if missing:
        print("   %d AppDir data files have no counterpart in the data (first 10):" % len(missing))
        for w in missing[:10]:
            print("      " + w)
        bad = 1
    if differ:
        print("   %d AppDir data files differ from the data (first 10):" % len(differ))
        for w in differ[:10]:
            print("      " + w)
        bad = 1
    if bad and not a.allow_diff:
        print("   the Linux and the Windows builds staged different data: refused (--allow-diff to go on)")
        return 1
    return 0


def parts(a):
    top = "SGW-" + a.stamp
    src = os.path.join(a.out, "data", top)
    for rel, p in rel_files(src):
        if rel.startswith("doc/data/") or rel in ("DATA_STAMP", "MANIFEST-data.txt"):
            continue
        part = part_of(rel)
        if not part:
            sys.exit("parts: %s is in the data but in no part" % rel)
        place(p, os.path.join(a.out, "data-%d" % part, top, rel))
    for part, docs in DATA_DOCS.items():
        d = os.path.join(a.out, "data-%d" % part, top, "doc", "data-%dof%d" % (part, PARTS))
        os.makedirs(d, exist_ok=True)
        for _, name in docs:
            if os.path.isfile(os.path.join(src, "doc", "data", name)):
                shutil.copy2(os.path.join(src, "doc", "data", name), os.path.join(d, name))
        with open(os.path.join(d, "README.txt"), "w", newline="\r\n") as f:
            f.write(DATA_README[part].format(stamp=a.stamp, n=PARTS))
    print("   the data in %d parts: %s" % (PARTS, ", ".join("data-%d" % i for i in range(1, PARTS + 1))))
    return 0


def manifest(a):
    d = os.path.abspath(a.dir)
    if a.part:
        n = a.parts
        zipname = "SGW-data-%s.zip" % a.stamp if n == 1 else "SGW-data-%s-%dof%d.zip" % (a.stamp, a.part, n)
        if a.part == 1:
            with open(os.path.join(d, "DATA_STAMP"), "w", newline="\n") as f:
                f.write("%s\nparts %d\nSerious Games Week game data: %s\n" % (a.stamp, n, "SGW-data-%s.zip" % a.stamp if n == 1 else "SGW-data-%s-*of%d.zip" % (a.stamp, n)))
        name = "MANIFEST-data.txt" if n == 1 else "MANIFEST-data-%dof%d.txt" % (a.part, n)
        head = ["# Serious Games Week %s: game data, part %d of %d (%s)" % (a.stamp, a.part, n, zipname),
                "# Ubuntu: the data next to SGW-linux-%s.AppImage. Windows: the data and the Windows zip extracted into one folder." % a.stamp,
                "# Each line: sha256, size in bytes, path in the folder SGW-%s." % a.stamp,
                "stamp " + a.stamp, "part %d of %d" % (a.part, n)]
    else:
        name = "MANIFEST-%s.txt" % a.pack
        head = ["# Serious Games Week %s: %s" % (a.stamp, a.pack), "# Each line: sha256, size in bytes, path.", "stamp " + a.stamp, "pack " + a.pack]
    target = os.path.join(d, a.into or "", name)
    lines, total, n_files = [], 0, 0
    for rel, p in rel_files(d):
        if os.path.islink(p) or os.path.abspath(p) == os.path.abspath(target):
            continue
        s = os.path.getsize(p)
        lines.append("%s %d %s" % (sha256(p), s, rel))
        total += s
        n_files += 1
    os.makedirs(os.path.dirname(target), exist_ok=True)
    with open(target, "w", newline="\n") as f:
        f.write("\n".join(head + lines) + "\n")
    print("   %s: %d files, %.1f MB" % (os.path.relpath(target, d), n_files, total / 1e6))
    return 0


WIN_BAD = re.compile(r'[<>:"\\|?*\x00-\x1f]')


def gate(a):
    names, tops, bad = {}, set(), []
    for z in a.zips:
        for n in zipfile.ZipFile(z).namelist():
            tops.add(n.split("/", 1)[0])
            if n.endswith("/"):
                continue
            if n in names:
                bad.append("in two zips (%s, %s): %s" % (os.path.basename(names[n]), os.path.basename(z), n))
            names[n] = z
            for c in n.split("/"):
                if WIN_BAD.search(c) or c.endswith((" ", ".")):
                    bad.append("a name Windows cannot hold: " + n)
    if len(tops) != 1:
        bad.append("more than one top folder: " + ", ".join(sorted(tops)))
    low = {}
    for n in names:
        low.setdefault(n.lower(), []).append(n)
    bad += ["names that differ only in case: " + " | ".join(v) for v in low.values() if len(v) > 1]
    longest = sorted(names, key=lambda n: (-len(n), n))
    print("   %d files in %d zip(s); the 5 longest paths (limit %d characters, the top folder included):" % (len(names), len(a.zips), a.max))
    for n in longest[:5]:
        print("   %4d %s" % (len(n), n))
    over = [n for n in longest if len(n) > a.max]
    if over:
        bad.append("%d paths longer than %d (Windows Explorer cannot unpack them under a usual folder)" % (len(over), a.max))
    for b in bad[:20]:
        print("   FAIL " + b)
    return 1 if bad else 0


def main():
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    sub = ap.add_subparsers(dest="cmd", required=True)
    s = sub.add_parser("split")
    s.add_argument("--stamp", required=True)
    s.add_argument("--win", required=True)
    s.add_argument("--lin")
    s.add_argument("--out", required=True)
    s.add_argument("--allow-diff", action="store_true")
    pa = sub.add_parser("parts")
    pa.add_argument("--stamp", required=True)
    pa.add_argument("--out", required=True)
    m = sub.add_parser("manifest")
    m.add_argument("--stamp", required=True)
    m.add_argument("--pack", default="data")
    m.add_argument("--part", type=int)
    m.add_argument("--parts", type=int, default=PARTS)
    m.add_argument("--into", help="where in DIR the manifest goes (default DIR itself)")
    m.add_argument("dir")
    g = sub.add_parser("gate")
    g.add_argument("--max", type=int, default=150)
    g.add_argument("zips", nargs="+")
    a = ap.parse_args()
    return {"split": split, "parts": parts, "manifest": manifest, "gate": gate}[a.cmd](a)


if __name__ == "__main__":
    sys.exit(main())
