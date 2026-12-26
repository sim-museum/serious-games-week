#!/usr/bin/env python3
# SPDX-License-Identifier: MPL-2.0
# This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
# distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
"""Sim Racing name guard (PO 12-18): no real person's name in what Sim Racing ships.

The banned list is NOT part of any shipped file: it is read from the file named by $SAT_BANNED_NAMES (one name per line,
'#' starts a comment). A line matches case-insensitively wherever it is not glued to other letters ("Name_spa_1.kj1" and
"Name55" match, "Namesake" does not); a space in a line matches any run of spaces. File contents (as UTF-8 and as
Latin-1), file and folder names and the member names of zip archives are all checked.

    sat_names_guard.py --source [RUST_REPO]     the Sim Racing crates of the Rust repository (git's tracked files)
    sat_names_guard.py --data [SGW_DIR]         the racer data the packages ship (SAT/racer, SAT/jrpkg/data as staged)
    sat_names_guard.py --package PATH [--all]   a staged package: a folder (AppDir, the Windows folder), a .zip or a .tar*;
                                                only its SAT/ data and the racer programs unless --all
Exit status: 0 clean, 1 a banned name was found (each hit is listed), 2 no banned list.
"""
import argparse
import functools
import os
import re
import subprocess
import sys
import tarfile
import zipfile

HERE = os.path.dirname(os.path.abspath(__file__))

SOURCE_PREFIXES = ("crates/games/racer", "data/books/racing/")
SOURCE_SKIP = ("data/books/racing/culture.md",)

DATA_TREES = ["SAT/racer", "SAT/jrpkg/data/gamesetups", "SAT/jrpkg/data/gamedata/cars/cars67", "SAT/jrpkg/data/gamedata/cars/cars55",
              "SAT/jrpkg/data/gamedata/sound", "SAT/jrpkg/data/gamedata/setups"]
DATA_TREES += [f"SAT/jrpkg/data/gamedata/tracks/{t}" for t in ("nurburg", "zandvort", "watglen", "monza", "spa67")]
DATA_TREES += [f"SAT/jrpkg/data/gamedata/cars/1967-X/{c}" for c in ("c06", "c26", "c09", "c20", "c28", "c17")]
DATA_FILES = ["SAT/jrpkg/data/JRDATA.txt", "SAT/jrpkg/data/gamedata/driv55.ini", "SAT/jrpkg/data/gamedata/Mods/GEM+/classic55.cst"]
DATA_SKIP = re.compile(r"^SAT/racer/start/|^SAT/racer/reference/reference logs/[^/]+/[^/]+\.ld$")

PACKAGE_PARTS = re.compile(r"(^|/)SAT/|(^|/)(bin/)?racer(_launcher|_coach)?(\.exe)?$")


def load_banned():
    p = os.environ.get("SAT_BANNED_NAMES", "")
    if not p or not os.path.isfile(p):
        return None
    names = []
    for line in open(p, encoding="utf-8"):
        line = line.split("#", 1)[0].strip()
        if line:
            names.append(line)
    return names


LETTERS = "A-Za-z\u00c0-\u024f"
ASCII_RUN = re.compile(rb"[A-Za-z]+")


def anchor(name):
    """The longest ASCII letter run of a banned name: a file is searched for the name only when it holds that run as a word."""
    return max(re.findall(r"[A-Za-z]+", name), key=len).lower().encode()


@functools.lru_cache(maxsize=4096)
def regex_for(names):
    alts = sorted({re.escape(n).replace(r"\ ", r"\s+") for n in names}, key=len, reverse=True)
    return re.compile(r"(?<![" + LETTERS + r"])(" + "|".join(alts) + r")(?![" + LETTERS + r"])", re.I)


class Scan:
    def __init__(self, names):
        self.by_anchor = {}
        for n in names:
            self.by_anchor.setdefault(anchor(n), []).append(n)
        self.hits, self.files = [], 0

    def candidates(self, b):
        runs = set(m.lower() for m in ASCII_RUN.findall(b))
        found = [n for a, ns in self.by_anchor.items() if a in runs for n in ns]
        return regex_for(tuple(sorted(found))) if found else None

    def text(self, where, b):
        rx = self.candidates(b)
        if rx is None:
            return
        seen = set()
        for enc in ("utf-8", "latin-1"):
            try:
                t = b.decode(enc)
            except UnicodeDecodeError:
                continue
            for m in rx.finditer(t):
                k = m.group(1).lower()
                if k in seen:
                    continue
                seen.add(k)
                line = t.count("\n", 0, m.start()) + 1
                self.hits.append((where, line, m.group(1)))

    def name(self, where):
        rx = self.candidates(where.encode("utf-8", "replace"))
        for m in (rx.finditer(where) if rx else ()):
            self.hits.append((where, 0, m.group(1)))

    def blob(self, where, b):
        self.files += 1
        self.name(where)
        self.text(where, b)
        if where.lower().endswith(".zip"):
            try:
                import io
                z = zipfile.ZipFile(io.BytesIO(b))
                for i in z.infolist():
                    self.blob(f"{where}!{i.filename}", z.read(i))
            except zipfile.BadZipFile:
                pass


def scan_source(repo, sc):
    files = subprocess.run(["git", "-C", repo, "ls-files", "-z"], capture_output=True, check=True).stdout.decode().split("\0")
    for f in files:
        if f and f.startswith(SOURCE_PREFIXES) and not f.startswith(SOURCE_SKIP):
            p = os.path.join(repo, f)
            if os.path.isfile(p):
                data = open(p, "rb").read()
                if f.endswith(".gz"):
                    import gzip
                    data = gzip.decompress(data)
                sc.blob(f, data)


def scan_tree(top, rel, sc, skip=None, keep=None):
    base = os.path.join(top, rel)
    if os.path.isfile(base):
        if not (skip and skip.search(rel)):
            sc.blob(rel, open(base, "rb").read())
        return
    for root, dirs, files in os.walk(base):
        dirs.sort()
        for d in dirs:
            sc.name(os.path.relpath(os.path.join(root, d), top))
        for f in sorted(files):
            r = os.path.relpath(os.path.join(root, f), top)
            if (skip and skip.search(r)) or (keep and not keep.search(r)):
                continue
            p = os.path.join(root, f)
            if os.path.isfile(p):
                sc.blob(r, open(p, "rb").read())


def scan_data(sgw, sc):
    for t in DATA_TREES + DATA_FILES:
        if os.path.exists(os.path.join(sgw, t)):
            scan_tree(sgw, t, sc, skip=DATA_SKIP)
        else:
            print(f"sat_names_guard: missing {t}", file=sys.stderr)


def scan_package(path, sc, everything):
    keep = None if everything else PACKAGE_PARTS
    if os.path.isdir(path):
        scan_tree(path, ".", sc, keep=keep)
    elif zipfile.is_zipfile(path):
        z = zipfile.ZipFile(path)
        for i in z.infolist():
            if i.is_dir() or (keep and not keep.search(i.filename)):
                continue
            sc.blob(i.filename, z.read(i))
    elif tarfile.is_tarfile(path):
        with tarfile.open(path) as t:
            for m in t:
                if m.isfile() and (everything or keep.search(m.name)):
                    sc.blob(m.name, t.extractfile(m).read())
    else:
        sys.exit(f"sat_names_guard: {path}: not a folder, zip or tar archive (extract an AppImage with --appimage-extract first)")


def main():
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    g = ap.add_mutually_exclusive_group(required=True)
    g.add_argument("--source", nargs="?", const=os.path.dirname(HERE))
    g.add_argument("--data", nargs="?", const=os.path.dirname(os.path.dirname(HERE)))
    g.add_argument("--package")
    ap.add_argument("--all", action="store_true", help="--package: every file, not only Sim Racing's")
    ap.add_argument("--max", type=int, default=50, help="hits to list")
    a = ap.parse_args()
    names = load_banned()
    if names is None:
        print("sat_names_guard: set SAT_BANNED_NAMES to the banned-name list (kept outside every package)", file=sys.stderr)
        return 2
    sc = Scan(names)
    if a.source is not None:
        scan_source(a.source, sc)
    elif a.data is not None:
        scan_data(a.data, sc)
    else:
        scan_package(a.package, sc, a.all)
    for where, line, what in sc.hits[: a.max]:
        print(f"{where}{':' + str(line) if line else ' (name)'}: {what}")
    print(f"sat_names_guard: {sc.files} files, {len(sc.hits)} hits from {len(names)} banned names")
    return 1 if sc.hits else 0


if __name__ == "__main__":
    sys.exit(main())
