#!/usr/bin/env python3
# SPDX-License-Identifier: MPL-2.0
# This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
# distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
# BUILD: python3 packaging/tools/personal_scan.py PATH...   (a folder, a file, an AppImage extract, a zip or tar archive)
import argparse
import collections
import getpass
import glob
import gzip
import io
import json
import lzma
import os
import re
import subprocess
import sys
import tarfile
import tomllib
import zipfile

HERE = os.path.dirname(os.path.abspath(__file__))
CFG_PATH = os.path.join(os.path.dirname(HERE), "source_ship.toml")


def login_name():
    return os.environ.get("SOURCE_SHIP_USER") or getpass.getuser()


def with_user(pattern, user):
    return pattern.replace("{user}", re.escape(user))


def deny_patterns(cfg, repos=()):
    user = login_name()
    pats = [(p, re.compile(with_user(p, user).encode())) for p in cfg["deny"]["patterns"]]
    extra = set()
    for r in repos:
        p = subprocess.run(["git", "-C", r, "config", "user.email"], capture_output=True)
        if p.returncode == 0 and p.stdout.strip():
            extra.add(("<git user.email>", p.stdout.strip().decode()))
    for f in glob.glob(os.path.expanduser("~/.agent-notes/projects/*/*.jsonl")):
        sid = os.path.basename(f)[:-6]
        if re.fullmatch(r"[0-9a-f-]{36}", sid):
            extra.add(("<agent session id>", sid))
    df = os.environ.get("SOURCE_SHIP_DENY_FILE", os.path.expanduser("~/.config/sgw/source-ship-deny.txt"))
    if os.path.isfile(df):
        for line in open(df, errors="replace"):
            line = line.strip()
            if line and not line.startswith("#"):
                extra.add(("<local deny file>", line))
    for label, lit in sorted(extra):
        pats.append((label, re.compile(re.escape(lit.encode()), re.I)))
    return pats, [a.replace("{user}", user).encode() for a in cfg["deny"].get("allow", [])]


_COMBINED = {}


def combined(pats):
    key = id(pats)
    if key not in _COMBINED:
        parts = []
        for k, (label, rx) in enumerate(pats):
            flags = "(?i:%s)" if rx.flags & re.I else "(?:%s)"
            parts.append(b"(?P<g%d>" % k + (flags.encode() % rx.pattern) + b")")
        _COMBINED[key] = re.compile(b"|".join(parts))
    return _COMBINED[key]


ANCHORS = {}


def anchors(pats):
    key = id(pats)
    if key not in ANCHORS:
        user = login_name().encode()
        cs = {user, b"claude", b"agent-a", b"ts.net"}
        ci = set()
        for label, rx in pats:
            if label.startswith("<"):
                lit = re.sub(rb"\\(.)", rb"\1", rx.pattern)
                (ci if b"@" in lit else cs).add(lit.lower() if b"@" in lit else lit)
        ANCHORS[key] = (sorted(cs), sorted(ci))
    return ANCHORS[key]


def scan_bytes(data, pats, allow):
    cs, ci = anchors(pats)
    if not any(a in data for a in cs):
        if not ci or b"@" not in data:
            return []
        low = data.lower()
        if not any(a in low for a in ci):
            return []
    hits = []
    rx = combined(pats)
    for m in rx.finditer(data):
        label = pats[int(m.lastgroup[1:])][0]
        if True:
            if any(a in data[max(0, m.start() - len(a)):m.end() + len(a)] for a in allow):
                continue
            hits.append(label)
    return hits


def kind_of(name, data):
    low = name.lower()
    if data[:4] == b"\x7fELF":
        return "ELF binary/library"
    if data[:2] == b"MZ":
        return "Windows exe/dll"
    ext = os.path.splitext(low)[1]
    if data[:2] == b"#!" or ext in (".sh", ".py", ".bash"):
        return "script"
    if ext in (".log", ".txt") and ("log" in low):
        return "log"
    if ext in (".md", ".txt", ".html", ".htm", ".pdf", ".rtf") or "/doc/" in low or "licen" in low:
        return "doc/text"
    if ext in (".json", ".toml", ".ini", ".cfg", ".conf", ".desktop", ".xml", ".yaml", ".yml", ".rules", ".plist"):
        return "config"
    if "cache" in low or ext in (".pyc", ".ji", ".so.cache"):
        return "cache"
    if b"\0" in data[:8000]:
        return "other binary data"
    return "other text"


def members(path, data):
    low = path.lower()
    try:
        if low.endswith((".tar.zst", ".tzst")):
            raw = subprocess.run(["zstd", "-dcq"], input=data, capture_output=True).stdout
            yield from tar_members(path, raw)
        elif low.endswith((".tar.gz", ".tgz", ".crate")):
            yield from tar_members(path, gzip.decompress(data))
        elif low.endswith(".tar.xz"):
            yield from tar_members(path, lzma.decompress(data))
        elif low.endswith(".tar"):
            yield from tar_members(path, data)
        elif low.endswith(".zip"):
            with zipfile.ZipFile(io.BytesIO(data)) as z:
                for i in z.infolist():
                    if not i.is_dir():
                        yield path + "!" + i.filename, z.read(i)
    except Exception as e:
        print("   cannot open %s: %s" % (path, e), file=sys.stderr)


def tar_members(path, raw):
    with tarfile.open(fileobj=io.BytesIO(raw)) as tf:
        for m in tf:
            if m.isfile():
                yield path + "!" + m.name, tf.extractfile(m).read()
            elif m.issym() or m.islnk():
                yield path + "!" + m.name + " -> link", m.linkname.encode()


def walk(paths):
    for p in paths:
        if os.path.isdir(p):
            for root, dirs, files in os.walk(p):
                dirs.sort()
                for f in sorted(files):
                    full = os.path.join(root, f)
                    if os.path.islink(full):
                        yield full + " -> link", os.readlink(full).encode()
                    elif os.path.isfile(full):
                        yield full, open(full, "rb").read()
                for d in dirs:
                    full = os.path.join(root, d)
                    if os.path.islink(full):
                        yield full + " -> link", os.readlink(full).encode()
        else:
            yield p, open(p, "rb").read()


def scan(paths, pats, allow, depth=2):
    per_file = collections.Counter()
    per_kind = collections.Counter()
    per_kind_files = collections.Counter()
    per_pat = collections.Counter()
    nfiles = 0

    def one(name, data, d, rel):
        nonlocal nfiles
        nfiles += 1
        h = scan_bytes(data, pats, allow)
        h += scan_bytes(rel.encode("utf-8", "surrogateescape"), pats, allow) and ["<file name>"] or []
        if h:
            k = kind_of(name, data)
            per_file[name] += len(h)
            per_kind[k] += len(h)
            per_kind_files[k] += 1
            for x in h:
                per_pat[x] += 1
        if d > 0:
            for n2, d2 in members(name, data):
                one(n2, d2, d - 1, n2.rsplit("!", 1)[-1])

    for p in paths:
        root = p if os.path.isdir(p) else os.path.dirname(p)
        for name, data in walk([p]):
            one(name, data, depth, os.path.relpath(name, root))
    return nfiles, per_file, per_kind, per_kind_files, per_pat


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("paths", nargs="+")
    ap.add_argument("--top", type=int, default=25)
    ap.add_argument("--json")
    ap.add_argument("--strip-prefix", default="")
    a = ap.parse_args()
    cfg = tomllib.load(open(CFG_PATH, "rb"))
    pats, allow = deny_patterns(cfg)
    nfiles, per_file, per_kind, per_kind_files, per_pat = scan(a.paths, pats, allow)
    print("files scanned (archive members included): %d; files with hits: %d; hits: %d" %
          (nfiles, len(per_file), sum(per_file.values())))
    print("by file type (files, hits):")
    for k, v in per_kind.most_common():
        print("  %-22s %6d %8d" % (k, per_kind_files[k], v))
    print("by pattern:")
    for k, v in per_pat.most_common():
        print("  %8d  %s" % (v, k))
    print("worst files:")
    for f, v in per_file.most_common(a.top):
        print("  %8d  %s" % (v, f.replace(a.strip_prefix, "")))
    if a.json:
        json.dump({"files": nfiles, "per_file": per_file, "per_kind": per_kind, "per_kind_files": per_kind_files,
                   "per_pattern": per_pat}, open(a.json, "w"), indent=1)
    return 1 if per_file else 0


if __name__ == "__main__":
    sys.exit(main())
