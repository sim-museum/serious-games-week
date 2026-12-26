#!/usr/bin/env python3
# SPDX-License-Identifier: MPL-2.0
# This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
# distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
# BUILD: python3 packaging/tools/source_ship.py --package appimage|windows|mac --out DIR [--dry-run]
import argparse
import collections
import fnmatch
import hashlib
import io
import json
import os
import re
import shutil
import subprocess
import sys
import tarfile
import tempfile
import time
import tomllib

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
import strip_comments as sc
import personal_scan as ps

SGW = os.environ.get("SGW_ROOT_DIR") or os.path.dirname(os.path.dirname(HERE))
CFG_PATH = os.path.join(os.path.dirname(HERE), "source_ship.toml")
SGW_PKG = os.path.dirname(os.path.dirname(HERE))
CARGO = os.environ.get("CARGO", os.path.expanduser("~/.cargo/bin/cargo"))


def say(msg):
    print(">> %s  (%s)" % (msg, time.strftime("%H:%M:%S")), flush=True)


def subst_env(p):
    def sub(m):
        name, default = m.group(1), m.group(2)
        return os.environ.get(name) or (default or "")
    return re.sub(r"\$\{(\w+)(?::-([^}]*))?\}", sub, p)


def expand(p):
    p = os.path.expanduser(subst_env(p))
    return p if os.path.isabs(p) else os.path.join(SGW, p)


def git(repo, *args, binary=False):
    p = subprocess.run(["git", "-C", repo] + list(args), capture_output=True, check=True)
    return p.stdout if binary else p.stdout.decode()


class Entry:
    __slots__ = ("path", "mode", "data", "link")

    def __init__(self, path, mode, data=None, link=None):
        self.path, self.mode, self.data, self.link = path, mode, data, link


def archive_entries(repo, rev="HEAD", paths=()):
    raw = git(repo, "archive", "--format=tar", rev, "--", *paths, binary=True) if paths else \
        git(repo, "archive", "--format=tar", rev, binary=True)
    out = []
    with tarfile.open(fileobj=io.BytesIO(raw)) as tf:
        for m in tf:
            if m.isfile():
                out.append(Entry(m.name, m.mode, tf.extractfile(m).read()))
            elif m.issym():
                out.append(Entry(m.name, m.mode, link=m.linkname))
    return out


def write_tar(entries, prefix, mtime, path, level):
    os.makedirs(os.path.dirname(path), exist_ok=True)
    p = subprocess.Popen(["zstd", "-q", "-f", "-%d" % level, "-T0", "-o", path], stdin=subprocess.PIPE)
    with tarfile.open(fileobj=p.stdin, mode="w|", format=tarfile.GNU_FORMAT) as tf:
        for e in sorted(entries, key=lambda e: e.path):
            ti = tarfile.TarInfo(prefix + e.path)
            ti.mtime = mtime
            ti.uid = ti.gid = 0
            ti.uname = ti.gname = ""
            if e.link is not None:
                ti.type = tarfile.SYMTYPE
                ti.linkname = e.link
                ti.mode = 0o777
                tf.addfile(ti)
            else:
                ti.mode = 0o755 if e.mode & 0o111 else 0o644
                ti.size = len(e.data)
                tf.addfile(ti, io.BytesIO(e.data))
    p.stdin.close()
    if p.wait():
        raise SystemExit("zstd failed for " + path)


def sha256(path):
    h = hashlib.sha256()
    with open(path, "rb") as f:
        for b in iter(lambda: f.read(1 << 20), b""):
            h.update(b)
    return h.hexdigest()


def matches(rel, globs):
    return any(fnmatch.fnmatch(rel, g) for g in globs)


class Report:
    def __init__(self):
        self.files = []
        self.converted = []
        self.left = []
        self.personal = []
        self.rewrites = []
        self.patches = []
        self.stats = {}
        self.deny = None
        self.status = {}
        self.licence_check = 0

    def add(self, repo, path, status, lang=None, removed=0, lines=0, how=""):
        self.files.append((repo, path, status, lang or "-", removed, lines, how))
        self.status[(repo, path)] = status


NOTICE = re.compile(r"(?i)(copyright\s*(\(c\)|\u00a9)|\(c\)\s*copyright|copyright\s+\d{4})")


def third_party_file(text, lang, holders):
    try:
        lexed = sc.lex(text, lang)
    except sc.LexError:
        return None
    for c in lexed.comments:
        body = text[c.start:c.end]
        for line in body.splitlines():
            if NOTICE.search(line) and not any(h.lower() in line.lower() for h in holders):
                return line.strip()[:100]
    return None


def strip_patch_text(text):
    lines = sc.nl_lines(text)
    out = []
    i = 0
    path = None
    removed_total = 0
    shift = 0
    while i < len(lines):
        ln = lines[i]
        if ln.startswith("+++ "):
            p = ln[4:].strip().split("\t")[0]
            path = p[2:] if p.startswith("b/") else p
            shift = 0
            out.append(ln)
            i += 1
            continue
        m = re.match(r"@@ -(\d+)(?:,(\d+))? \+(\d+)(?:,(\d+))? @@(.*)$", ln.rstrip("\r\n"))
        if not m:
            out.append(ln)
            i += 1
            continue
        old_n = int(m.group(2)) if m.group(2) is not None else 1
        new_n = int(m.group(4)) if m.group(4) is not None else 1
        j = i + 1
        hunk = []
        so = sn = 0
        while j < len(lines) and (so < old_n or sn < new_n or lines[j].startswith("\\")):
            h = lines[j]
            t = h[:1]
            if t == "\\":
                pass
            elif t == "+":
                sn += 1
            elif t == "-":
                so += 1
            else:
                so += 1
                sn += 1
                if t != " ":
                    h = " " + h
            hunk.append(h)
            j += 1
        lang = sc.detect_lang(path or "", None)
        new_hunk = hunk
        if lang and m.group(1) == "0" and old_n == 0:
            new_hunk, removed = strip_new_file(hunk, lang, path)
            removed_total += removed
        elif lang:
            new_hunk, removed = strip_hunk(hunk, lang)
            removed_total += removed
        nd = sum(1 for h in new_hunk if h[:1] in (" ", "+"))
        nc = int(m.group(3)) + shift
        shift += nd - new_n
        out.append("@@ -%s%s +%d,%d @@%s\n" % (m.group(1), "," + m.group(2) if m.group(2) is not None else "", nc, nd, m.group(5)))
        out.extend(new_hunk)
        i = j
    return "".join(out), removed_total


def strip_new_file(hunk, lang, path):
    plus = [h for h in hunk if h[:1] == "+"]
    if len(plus) != len(hunk) - sum(1 for h in hunk if h[:1] == "\\"):
        return hunk, 0
    text = "".join(h[1:] for h in plus)
    noeol = any(h[:1] == "\\" for h in hunk)
    if noeol and text.endswith("\n"):
        text = text[:-1]
    try:
        r = sc.strip_text(text, lang)
    except sc.LexError:
        return hunk, 0
    if r.text == text:
        return hunk, 0
    ok, how = sc.verify(text, r.text, lang, path)
    if ok is False:
        return hunk, 0
    if ok is None:
        return strip_hunk(hunk, lang)
    out = ["+" + ln for ln in sc.nl_lines(r.text)]
    if out and not out[-1].endswith("\n"):
        out[-1] += "\n"
        out.append("\\ No newline at end of file\n")
    return out, r.removed


def strip_hunk(hunk, lang):
    side = [(k, h) for k, h in enumerate(hunk) if h[:1] in (" ", "+")]
    frag = "".join(h[1:] if h[1:].endswith("\n") else h[1:] + "\n" for _, h in side)
    added = {n + 1 for n, (_, h) in enumerate(side) if h[0] == "+"}
    try:
        lexed = sc.lex(frag, lang)
    except sc.LexError:
        return hunk, 0
    starts = [0]
    for _, h in side:
        starts.append(starts[-1] + len(h[1:] if h[1:].endswith("\n") else h[1:] + "\n"))
    mask = [False] * len(frag)
    removed = 0
    for cmt in sc.group_blocks(frag, sorted(lexed.comments, key=lambda c: c.start)):
        raw = "".join(frag[c.start:c.end] for c in cmt)
        if sc.is_licence(raw):
            continue
        for c in cmt:
            l0 = sc.line_of(frag, c.start)
            l1 = sc.line_of(frag, c.end)
            if any(n not in added for n in range(l0, l1 + 1)) or sc.is_build_note(frag[c.start:c.end]):
                continue
            for k in range(c.start, c.end):
                if frag[k] != "\n":
                    mask[k] = True
            removed += 1
    res = []
    keep_side = {}
    for n, (k, h) in enumerate(side):
        a, b = starts[n], starts[n + 1]
        if not any(mask[a:b]):
            continue
        body = "".join(frag[x] for x in range(a, b) if not mask[x])
        ending = "\r\n" if h.endswith("\r\n") else "\n"
        body = body.rstrip("\r\n").rstrip(" \t")
        keep_side[k] = None if body.strip() == "" else "+" + body + ending
    for k, h in enumerate(hunk):
        if k in keep_side:
            if keep_side[k] is not None:
                res.append(keep_side[k])
        else:
            res.append(h)
    return res, removed


class Shipper:
    def __init__(self, cfg, package, out, allow_dirty=False, report=None, work=None, verbose=False):
        self.cfg = cfg
        self.package = package
        self.out = out
        self.allow_dirty = allow_dirty
        self.report = report or Report()
        self.level = int(os.environ.get("SOURCE_SHIP_ZSTD_LEVEL", cfg["settings"]["zstd_level"]))
        self.work = work
        self.verbose = verbose
        self.holders = cfg["settings"]["our_holders"]
        self.detect = {r["name"]: r.get("detect_third_party", False) for r in cfg["repo"]}
        user = ps.login_name()
        self.scrub = [(re.compile(ps.with_user(x["re"], user)), x["to"], x["why"]) for x in cfg.get("scrub", [])]
        self.scrub_count = collections.Counter()
        self.file_status = {}
        self.mpl = collections.Counter()
        self.mpl_expect = {}
        self.mpl_foreign = []
        self.scrub_files = collections.Counter()
        self.rust_pairs = []
        self.julia_pairs = []
        self.repo_entries = {}
        self.repo_meta = {}

    def repos(self):
        return list(self.cfg["repo"])

    def other_platform_globs(self, repo):
        mine = self.cfg["packages"][self.package]
        out = []
        for plat, items in self.cfg["platform_files"].items():
            if plat == mine:
                continue
            for it in items:
                r, g = it.split(":", 1)
                if r == repo:
                    out.append((plat, g))
        return out

    def check_repo(self, r):
        path = expand(r["path"])
        if not os.path.exists(os.path.join(path, ".git")):
            raise SystemExit("source_ship: %s is not a git checkout (%s)" % (r["name"], path))
        if r.get("branch"):
            want = subst_env(r["branch"])
            br = git(path, "branch", "--show-current").strip()
            if br != want:
                raise SystemExit("source_ship: %s is on branch %s, not %s" % (path, br, want))
        dirty = subprocess.run(["git", "-C", path, "diff", "--quiet", "HEAD", "--"] + r.get("paths", []))
        if dirty.returncode:
            if not self.allow_dirty:
                raise SystemExit("source_ship: %s has uncommitted changes: commit before packing" % path)
            print("   WARNING: %s has uncommitted changes (--allow-dirty: HEAD ships without them)" % path)
        return path

    def strip_repo(self, r):
        path = self.check_repo(r)
        name = r["name"]
        head = git(path, "rev-parse", "HEAD").strip()
        mtime = int(git(path, "log", "-1", "--format=%ct", "HEAD").strip())
        if r.get("changes_since"):
            diff = git(path, "diff", "--binary", "--full-index", r["changes_since"], "HEAD", binary=True)
            entries = [Entry(r["patch_name"], 0o644, diff)]
        else:
            entries = archive_entries(path, "HEAD", r.get("paths", []))
        excl = self.cfg["exclude"]["globs"]
        unmod = self.cfg["unmodified"]["globs"] + r.get("unmodified", [])
        other = self.other_platform_globs(name)
        kept = []
        for e in entries:
            if matches(e.path, excl):
                self.report.add(name, e.path, "excluded (local notes or generated files)")
                continue
            plat = next((p for p, g in other if fnmatch.fnmatch(e.path, g)), None)
            if plat:
                self.report.add(name, e.path, "excluded (%s packaging)" % plat)
                continue
            kept.append(e)
            if e.link is not None:
                self.report.add(name, e.path, "symlink")
                continue
            self.strip_entry(name, e, unmod)
        for rw in self.cfg.get("rewrite", []):
            if rw["repo"] != name:
                continue
            for e in kept:
                if e.path == rw["path"]:
                    t = e.data.decode("utf-8")
                    n = re.subn(rw["from_re"], lambda m: rw["to"], t)
                    if n[1]:
                        e.data = n[0].encode("utf-8")
                        self.report.rewrites.append((name, e.path, rw["why"]))
                    else:
                        print("   NOTE: rewrite rule for %s:%s did not match" % (name, e.path))
        self.repo_entries[name] = kept
        self.repo_meta[name] = (head, mtime, path)

    def bob_original(self, r):
        path = expand(r["path"])
        base = self.cfg["mpl"]["bob_original"]
        orig = {p.lower() for p in git(path, "ls-tree", "-r", "--name-only", base).splitlines()}
        added = set(git(path, "log", "--diff-filter=A", "-M", "--format=", "--name-only", base + "..HEAD").split())
        return orig, added

    def add_licence_headers(self):
        m = self.cfg["mpl"]
        self.mpl = collections.Counter()
        self.mpl_expect = {}
        for r in self.cfg["repo"]:
            name = r["name"]
            if name not in self.repo_entries:
                continue
            orig = added = None
            if name == "bob":
                orig, added = self.bob_original(r)
            for e in self.repo_entries[name]:
                if e.link is not None:
                    continue
                lang = sc.detect_lang(e.path, e.data)
                if not lang or lang not in m["langs"]:
                    continue
                key = (name, e.path)
                if name not in m["repos"]:
                    self.mpl["other licence (%s)" % name] += 1
                    continue
                status = self.file_status.get(key, "")
                if status.startswith("third-party") or status.startswith("left"):
                    self.mpl["third-party or unstripped"] += 1
                    self.mpl_expect[key] = ("unchanged", hashlib.sha256(e.data).hexdigest())
                    continue
                if name == "bob" and (e.path.lower() in orig or e.path not in added):
                    self.mpl["bob: Empire Interactive's original file"] += 1
                    self.mpl_expect[key] = ("unchanged", hashlib.sha256(e.data).hexdigest())
                    continue
                text, enc = sc.decode(e.data)
                if sc.has_mpl(text):
                    self.mpl["already MPL-2.0"] += 1
                    self.mpl_expect[key] = ("mpl", None)
                    continue
                try:
                    lx = sc.lex(text, lang)
                except sc.LexError:
                    lx = None
                foreign = lx and any(sc.is_licence(text[c.start:c.end]) for c in lx.comments)
                if foreign:
                    self.mpl["another licence notice kept"] += 1
                    self.mpl_foreign.append((name, e.path))
                    self.mpl_expect[key] = ("unchanged", hashlib.sha256(e.data).hexdigest())
                    continue
                new = sc.add_mpl(text, lang)
                e.data = new.encode(enc, "surrogateescape") if enc == "utf-8" else new.encode(enc)
                self.mpl["MPL-2.0 notice added"] += 1
                self.mpl["MPL-2.0 notice added: %s" % name] += 1
                self.mpl_expect[key] = ("mpl", None)

    def verify_licence_headers(self, out):
        bad = []
        n = 0
        for name in self.repo_entries:
            dest = os.path.join(out, "src", name + "-src.tar.zst")
            if not os.path.exists(dest):
                continue
            raw = subprocess.run(["zstd", "-dcq", dest], capture_output=True).stdout
            pre = self.prefix(name)
            with tarfile.open(fileobj=io.BytesIO(raw)) as tf:
                for mem in tf:
                    if not mem.isfile():
                        continue
                    key = (name, mem.name[len(pre):])
                    if key not in self.mpl_expect:
                        continue
                    n += 1
                    data = tf.extractfile(mem).read()
                    kind, digest = self.mpl_expect[key]
                    if kind == "mpl" and not sc.has_mpl(data.decode("utf-8", "replace")):
                        bad.append("%s:%s has no MPL notice" % key)
                    if kind == "unchanged" and hashlib.sha256(data).hexdigest() != digest:
                        bad.append("%s:%s was altered" % key)
        if bad:
            raise SystemExit("source_ship: licence header check failed:\n   " + "\n   ".join(bad[:30]))
        self.report.licence_check = n
        print("   licence headers: %d files checked, every our-code file has the MPL notice, no other-licence file altered" % n)

    def scrub_all(self):
        for name, entries in self.repo_entries.items():
            for e in entries:
                self.scrub_entry(name, e)

    def scrub_entry(self, repo, e):
        data = e.link.encode() if e.link is not None else e.data
        if b"\0" in data[:8000]:
            return
        text, enc = sc.decode(data)
        new = text
        for k, (rx, to, why) in enumerate(self.scrub):
            new, n = rx.subn(to, new)
            if n:
                self.scrub_count[k] += n
                self.scrub_files[(k, "test or tool" if re.search(r"(^|/)(tests?|oracle|tools|gate)/", e.path) else "other")] += 1
        if new != text:
            out = new.encode(enc, "surrogateescape") if enc == "utf-8" else new.encode(enc)
            if e.link is not None:
                e.link = out.decode()
            else:
                e.data = out

    def strip_entry(self, repo, e, unmod):
        rel = e.path
        if matches(rel, unmod):
            self.report.add(repo, rel, "third-party (listed)")
            return
        if rel.endswith(".patch") or rel.endswith(".diff"):
            self.strip_patch_entry(repo, e)
            return
        lang = sc.detect_lang(rel, e.data)
        if not lang:
            self.report.add(repo, rel, "not source (left as is)")
            return
        text, enc = sc.decode(e.data)
        tp = third_party_file(text, lang, self.holders) if self.detect.get(repo) else None
        if tp:
            self.report.add(repo, rel, "third-party (copyright: %s)" % tp, lang)
            return
        try:
            r = sc.strip_text(text, lang)
        except sc.LexError as ex:
            self.report.add(repo, rel, "left: lexer refused (%s)" % ex, lang)
            self.report.left.append((repo, rel, "lexer: %s" % ex))
            return
        if r.text == text:
            self.report.add(repo, rel, "no comments", lang)
            return
        ok, how = sc.verify(text, r.text, lang, rel)
        if ok is False:
            self.report.add(repo, rel, "left: check failed (%s)" % how, lang)
            self.report.left.append((repo, rel, how))
            return
        for ln, attr in r.converted:
            self.report.converted.append((repo, rel, ln, attr))
        new = r.text.encode(enc, "surrogateescape") if enc == "utf-8" else r.text.encode(enc)
        if ok is None:
            pair = (repo, rel, e.data, new, r)
            (self.rust_pairs if lang == "rust" else self.julia_pairs).append((e, pair))
        e.data = new
        self.report.add(repo, rel, "stripped", lang, r.removed, r.removed_lines, how)

    def strip_patch_entry(self, repo, e):
        text, enc = sc.decode(e.data)
        new, removed = strip_patch_text(text)
        key = "%s:%s" % (repo, e.path)
        up = next((u for u in self.cfg.get("patch_upstream", []) if u["patch"] == key), None)
        if new == text:
            self.report.add(repo, e.path, "no comments in added lines", "patch")
            return
        how = "hunk lexing"
        if up:
            ok, how = check_patch(expand(up["git"]), up["rev"], text, new)
            if ok is False:
                self.report.add(repo, e.path, "left: patch check failed (%s)" % how, "patch")
                self.report.left.append((repo, e.path, how))
                return
        else:
            how = "hunk lexing only (no upstream tree here to apply it to)"
        e.data = new.encode(enc)
        self.report.patches.append((repo, e.path, removed, how))
        self.report.add(repo, e.path, "stripped", "patch", removed, 0, how)

    def batch_checks(self, helper):
        if self.rust_pairs:
            bad = run_rust_check(helper, [p for _, p in self.rust_pairs], self.work)
            self.report.stats["rust"] = bad.pop("__stats__")
            for e, (repo, rel, orig, new, r) in self.rust_pairs:
                if rel in bad.get(repo, {}):
                    e.data = orig
                    self.report.left.append((repo, rel, "rust token check: " + bad[repo][rel]))
                    self.report.files = [f for f in self.report.files if not (f[0] == repo and f[1] == rel)]
                    self.report.add(repo, rel, "left: rust token check failed", "rust")
        if self.julia_pairs:
            bad = run_julia_check([p for _, p in self.julia_pairs], self.work)
            for e, (repo, rel, orig, new, r) in self.julia_pairs:
                if rel in bad.get(repo, {}):
                    e.data = orig
                    self.report.left.append((repo, rel, "julia parse check: " + bad[repo][rel]))
                    self.report.files = [f for f in self.report.files if not (f[0] == repo and f[1] == rel)]
                    self.report.add(repo, rel, "left: julia parse check failed", "julia")

    def prefix(self, name):
        r = next(x for x in self.cfg["repo"] if x["name"] == name)
        return os.path.normpath(os.path.join("sgw", r["layout"])) + "/"

    def epoch(self):
        if os.environ.get("SOURCE_DATE_EPOCH"):
            return int(os.environ["SOURCE_DATE_EPOCH"])
        return max(m[1] for m in self.repo_meta.values())

    def write_repo(self, name, dest, prefix=None):
        write_tar(self.repo_entries[name], prefix if prefix is not None else self.prefix(name), self.epoch(), dest, self.level)


def check_patch(upstream, rev, old, new):
    if not os.path.isdir(upstream):
        return None, "no upstream tree %s" % upstream
    with tempfile.TemporaryDirectory() as t:
        files = set(re.findall(r"(?m)^--- a/(\S+)", old)) | set(re.findall(r"(?m)^\+\+\+ b/(\S+)", old)) | \
            set(re.findall(r"(?m)^diff --git a/(\S+) b/", old))
        res = {}
        for tag, patch in (("old", old), ("new", new)):
            d = os.path.join(t, tag)
            os.makedirs(d)
            for f in files:
                try:
                    data = git(upstream, "show", "%s:%s" % (rev, f), binary=True)
                except subprocess.CalledProcessError:
                    continue
                os.makedirs(os.path.dirname(os.path.join(d, f)) or d, exist_ok=True)
                open(os.path.join(d, f), "wb").write(data)
            pf = os.path.join(t, tag + ".patch")
            open(pf, "w", encoding="utf-8", errors="surrogateescape").write(patch)
            p = subprocess.run(["git", "apply", "--whitespace=nowarn", pf], cwd=d, capture_output=True)
            if p.returncode:
                p = subprocess.run(["patch", "-s", "-p1", "-i", pf], cwd=d, capture_output=True)
                if p.returncode:
                    return False, "%s patch does not apply: %s" % (tag, p.stderr.decode()[:200])
            res[tag] = d
        for f in sorted(files):
            a = os.path.join(res["old"], f)
            b = os.path.join(res["new"], f)
            if not os.path.exists(a):
                continue
            ta, _ = sc.decode(open(a, "rb").read())
            tb, _ = sc.decode(open(b, "rb").read())
            lang = sc.detect_lang(f, None)
            if ta == tb:
                continue
            if not lang:
                return False, "%s changed but has no language check" % f
            ok, how = sc.verify(ta, tb, lang, f)
            if ok is False:
                return False, "%s: %s" % (f, how)
        return True, "applied to %s@%s; changed files checked by their language oracle" % (os.path.basename(upstream), rev[:12])


def run_rust_check(helper, pairs, work):
    d = tempfile.mkdtemp(dir=work, prefix="rustcheck-")
    lst = []
    for k, (repo, rel, orig, new, r) in enumerate(pairs):
        a = os.path.join(d, "%d.orig.rs" % k)
        b = os.path.join(d, "%d.new.rs" % k)
        open(a, "wb").write(orig)
        open(b, "wb").write(new)
        lst.append("%s\t%s\t%d\n" % (a, b, len(r.converted)))
    p = subprocess.run([helper], input="".join(lst).encode(), capture_output=True)
    bad = {}
    lines = p.stdout.decode().splitlines()
    if p.returncode or len(lines) != len(pairs):
        raise SystemExit("rust token check failed to run: %s" % p.stderr.decode()[-500:])
    stats = {"files": 0, "removed_docs": 0, "kept_docs": 0, "spacing": 0, "parse": 0}
    for (repo, rel, *_), ln in zip(pairs, lines):
        if not ln.startswith("OK"):
            bad.setdefault(repo, {})[rel] = ln
            continue
        stats["files"] += 1
        for kv in ln.split("\t")[1:]:
            k, v = kv.split("=")
            if k == "parse":
                stats["parse"] += v == "true"
            elif k in stats:
                stats[k] += int(v)
    bad["__stats__"] = stats
    shutil.rmtree(d)
    return bad


def run_julia_check(pairs, work):
    jl = shutil.which("julia") or os.path.expanduser("~/.juliaup/bin/julia")
    bad = {}
    if not os.path.exists(jl):
        for repo, rel, orig, new, r in pairs:
            ok = sc.code_lines(sc.decode(orig)[0], "julia") == sc.code_lines(sc.decode(new)[0], "julia")
            if not ok:
                bad.setdefault(repo, {})[rel] = "code lines differ"
        return bad
    d = tempfile.mkdtemp(dir=work, prefix="jlcheck-")
    lst = []
    for k, (repo, rel, orig, new, r) in enumerate(pairs):
        a = os.path.join(d, "%d.orig.jl" % k)
        b = os.path.join(d, "%d.new.jl" % k)
        open(a, "wb").write(orig)
        open(b, "wb").write(new)
        lst.append("%s\t%s\n" % (a, b))
    open(os.path.join(d, "list"), "w").write("".join(lst))
    prog = ('z(x) = x isa LineNumberNode ? nothing : x isa Expr ? Expr(x.head, map(z, x.args)...) : x; '
            'for l in eachline(ARGS[1]); a, b = split(l, "\\t"); '
            'x = z(Meta.parseall(read(a, String))); y = z(Meta.parseall(read(b, String))); '
            'println(x == y ? "OK" : "DIFF"); end')
    p = subprocess.run([jl, "--startup-file=no", "-e", prog, os.path.join(d, "list")], capture_output=True)
    lines = p.stdout.decode().splitlines()
    if p.returncode or len(lines) != len(pairs):
        raise SystemExit("julia check failed to run: %s" % p.stderr.decode()[-500:])
    for (repo, rel, *_), ln in zip(pairs, lines):
        if ln != "OK":
            bad.setdefault(repo, {})[rel] = ln
    shutil.rmtree(d)
    return bad



def build_rust_helper(work):
    src = os.path.join(HERE, "rust_tokcmp")
    b = os.path.join(work, "rust_tokcmp")
    shutil.rmtree(b, ignore_errors=True)
    shutil.copytree(src, b)
    env = dict(os.environ, CARGO_TARGET_DIR=os.path.join(work, "rust_tokcmp-target"))
    cmd = [CARGO, "+1.100.1", "build", "-q", "--release", "--locked"]
    if subprocess.run(cmd + ["--offline"], cwd=b, env=env, capture_output=True).returncode:
        subprocess.run(cmd, cwd=b, env=env, check=True)
    return os.path.join(work, "rust_tokcmp-target", "release", "rust_tokcmp")


LICENCE_FAMILY = re.compile(r"\b(L?GPL|MPL|Mozilla Public)", re.I)


def copyleft_only(lic):
    if not LICENCE_FAMILY.search(lic):
        return False
    if " AND " in lic or " OR " not in lic:
        return True
    return all(LICENCE_FAMILY.search(p) for p in re.split(r"\s+OR\s+", lic.strip("()")))


def offer_crates(cfg):
    out = {}
    for m in cfg["rust_manifests"]:
        man = expand(m)
        cmd = [CARGO, "metadata", "--format-version", "1", "--locked", "--manifest-path", man]
        p = subprocess.run(cmd + ["--offline"], capture_output=True, cwd=os.path.dirname(man))
        if p.returncode:
            p = subprocess.run(cmd, capture_output=True, cwd=os.path.dirname(man))
        if p.returncode:
            raise SystemExit("cargo metadata failed for %s: %s" % (man, p.stderr.decode()[-300:]))
        for pk in json.loads(p.stdout)["packages"]:
            lic = pk.get("license") or ""
            if pk.get("source") and copyleft_only(lic):
                out[(pk["name"], pk["version"])] = lic
    return [("Rust crate %s" % n, v, lic, "https://crates.io/crates/%s/%s (cargo fetch gets it)" % (n, v), "")
            for (n, v), lic in sorted(out.items())]


def offer_debs(binaries):
    libs = set()
    for root, _, files in os.walk(binaries):
        for f in files:
            if ".so" in f and os.path.isfile(os.path.join(root, f)):
                libs.add(f)
    pkgs = {}
    for lib in sorted(libs):
        for d in ("/usr/lib/x86_64-linux-gnu/", "/lib/x86_64-linux-gnu/"):
            p = subprocess.run(["dpkg", "-S", d + lib], capture_output=True)
            if p.returncode == 0:
                pkgs.setdefault(p.stdout.decode().split(":")[0], []).append(lib)
                break
    out = []
    for pkg, ls in sorted(pkgs.items()):
        c = "/usr/share/doc/%s/copyright" % pkg
        try:
            text = open(c, errors="replace").read()
        except OSError:
            continue
        if not LICENCE_FAMILY.search(text):
            continue
        q = subprocess.run(["dpkg-query", "-W", "-f=${Version}\t${source:Package}\t${source:Version}\n", pkg], capture_output=True)
        first = (q.stdout.decode().splitlines() or [""])[0]
        ver, src, srcver = (first.split("\t") + ["", "", ""])[:3]
        lic = ", ".join(sorted({x.upper().rstrip(".").replace("-3.0", "-3").replace("-2.0", "-2") for x in
                                re.findall(r"\b(LGPL-[0-9.]+|GPL-[0-9.]+|MPL-[0-9.]+)", text)})) or "see its copyright file"
        out.append(("Ubuntu 26.04 package %s (%s)" % (pkg, ", ".join(ls)), ver, lic,
                    "apt-get source %s=%s ; https://launchpad.net/ubuntu/+source/%s/%s" % (src, srcver, src, srcver), ""))
    return out
PERSONAL_HOME = re.compile(r"/home/[A-Za-z0-9_.-]+")
SECRET = re.compile(r"(sk-[A-Za-z0-9_-]{20,}|ghp_[A-Za-z0-9]{30,}|AKIA[0-9A-Z]{16}|xox[bp]-[A-Za-z0-9-]{20,}|-----BEGIN [A-Z ]*PRIVATE KEY)")
EMAIL = re.compile(r"[A-Za-z0-9._%+-]+@[A-Za-z0-9-]+(?:\.[A-Za-z0-9-]+)*\.[A-Za-z]{2,}")


def personal_scan(shipper):
    emails = set()
    for r in shipper.repos():
        for key in ("user.email",):
            try:
                v = git(expand(r["path"]), "config", key).strip()
                if v:
                    emails.add(v.lower())
            except subprocess.CalledProcessError:
                pass
    hits = []
    po_hits = 0
    for name, entries in shipper.repo_entries.items():
        for e in entries:
            if e.data is None or b"\0" in e.data[:8000]:
                continue
            text = e.data.decode("utf-8", "replace")
            if SECRET.search(text):
                po_hits += 1
                hits.append((name, e.path, 0, "SECRET", "<key-like text>", ""))
            for n, line in enumerate(text.splitlines(), 1):
                if "@" in line:
                    for m in EMAIL.finditer(line):
                        addr = m.group(0).lower()
                        if addr in emails:
                            po_hits += 1
                            hits.append((name, e.path, n, "PO-EMAIL", "<the PO's address>", ""))
                        else:
                            hits.append((name, e.path, n, "email", m.group(0), ""))
    shipper.report.personal = hits
    return po_hits


def tool_versions():
    def v(cmd):
        try:
            p = subprocess.run(cmd, capture_output=True, timeout=30)
            return (p.stdout or p.stderr).decode().strip().splitlines()[0]
        except Exception:
            return "not found"
    vs = [
        ("rustc", v([os.path.join(os.path.dirname(CARGO), "rustc"), "+1.100.1", "-V"])),
        ("cargo", v([CARGO, "+1.100.1", "-V"])),
        ("cmake", v(["cmake", "--version"])),
        ("ninja", v(["ninja", "--version"])),
        ("meson", v(["meson", "--version"])),
        ("gcc", v(["gcc", "--version"])),
        ("g++", v(["g++", "--version"])),
        ("x86_64-w64-mingw32-g++-posix", v(["x86_64-w64-mingw32-g++-posix", "--version"])),
        ("x86_64-w64-mingw32-gcc-posix", v(["x86_64-w64-mingw32-gcc-posix", "--version"])),
        ("python3", v(["python3", "--version"])),
        ("zstd", v(["zstd", "--version"])),
        ("git", v(["git", "--version"])),
        ("autoconf", v(["autoconf", "--version"])),
    ]
    pk = ["libopenblas-dev", "libopenblas0", "protobuf-compiler", "libprotobuf-dev", "libeigen3-dev", "zlib1g-dev",
          "libsdl2-dev", "libopenal-dev", "libfluidsynth-dev", "libdds0", "libdds-dev", "ocl-icd-libopencl1",
          "ocl-icd-opencl-dev", "libusb-1.0-0-dev", "libmxml-dev", "qtbase5-dev", "mingw-w64", "g++-mingw-w64-x86-64-posix",
          "libfontconfig1", "libfreetype6", "libudev1", "libxkbcommon0", "libasound2-dev", "libxss1"]
    p = subprocess.run(["dpkg-query", "-W", "-f=${Package} ${Version}\\n"] + pk, capture_output=True)
    pkgs = sorted({ln for ln in p.stdout.decode().splitlines() if ln.split(" ")[1:2] != [""]})
    return vs, pkgs




def main():
    ap = argparse.ArgumentParser(description="the source folder of one package")
    ap.add_argument("--package", choices=["appimage", "windows", "mac"])
    ap.add_argument("--out")
    ap.add_argument("--binaries", help="the staged package (AppDir or release folder): its bundled libraries join the offer")
    ap.add_argument("--dry-run", action="store_true")
    ap.add_argument("--allow-dirty", action="store_true")
    ap.add_argument("--repo", help="only this repository, as one tarball (--tar)")
    ap.add_argument("--tar")
    ap.add_argument("--prefix")
    ap.add_argument("--keep-work", action="store_true")
    ap.add_argument("--release", default=os.environ.get("SGW_RELEASE", ""))
    a = ap.parse_args()
    cfg = tomllib.load(open(CFG_PATH, "rb"))
    package = a.package or "appimage"
    work = None

    if a.repo:
        r = next((x for x in cfg["repo"] if x["name"] == a.repo), None)
        if not r or not a.tar:
            raise SystemExit("--repo NAME --tar FILE")
        work = tempfile.mkdtemp(prefix="source-ship-", dir=os.environ.get("SOURCE_SHIP_WORK"))
        sh = Shipper(cfg, package, None, a.allow_dirty, work=work)
        sh.strip_repo(r)
        if personal_scan(sh):
            raise SystemExit("source_ship: the PO's e-mail address or key-like text is in %s: refused" % a.repo)
        if sh.rust_pairs or sh.julia_pairs:
            sh.batch_checks(build_rust_helper(work))
        sh.scrub_all()
        sh.file_status = sh.report.status
        sh.add_licence_headers()
        sh.write_repo(r["name"], a.tar, a.prefix)
        final_deny_scan(sh, [a.tar])
        shutil.rmtree(work)
        st = [f for f in sh.report.files if f[2] == "stripped"]
        print("%s: %d files, %d stripped, %d left as they were after a failed check" %
              (a.tar, len(sh.report.files), len(st), len(sh.report.left)))
        return 0

    if not a.package:
        raise SystemExit("--package appimage|windows|mac")
    if a.dry_run:
        return dry_run(cfg, a.package)
    if not a.out:
        raise SystemExit("--out DIR")
    out = os.path.abspath(a.out)
    if os.path.exists(out):
        if os.listdir(out) and not os.path.exists(os.path.join(out, "MANIFEST.txt")) and not os.path.isdir(os.path.join(out, "src")):
            raise SystemExit("source_ship: %s exists and is not a source folder: not replaced" % out)
        shutil.rmtree(out)
    os.makedirs(out)
    work = tempfile.mkdtemp(prefix="source-ship-work-", dir=os.environ.get("SOURCE_SHIP_WORK") or os.path.dirname(out))
    sh = Shipper(cfg, a.package, out, a.allow_dirty, work=work)
    t0 = time.time()
    for r in sh.repos():
        say("strip %s" % r["name"])
        sh.strip_repo(r)
    say("rust token check helper (syn)")
    helper = build_rust_helper(work)
    say("batch checks: %d Rust files, %d Julia files" % (len(sh.rust_pairs), len(sh.julia_pairs)))
    sh.batch_checks(helper)
    say("scrub the personal and machine-specific strings (source_ship.toml [[scrub]])")
    sh.scrub_all()
    say("MPL-2.0 notices on our code")
    sh.file_status = sh.report.status
    sh.add_licence_headers()
    say("personal data scan")
    if personal_scan(sh):
        raise SystemExit("source_ship: the PO's e-mail address or key-like text is in the staged source: refused")
    say("write the repository tarballs")
    manifest = []
    for name in sh.repo_entries:
        dest = os.path.join(out, "src", name + "-src.tar.zst")
        sh.write_repo(name, dest)
        manifest.append((dest, sh.repo_meta[name][0]))
    say("the written offer: GPL, LGPL and MPL components in binary form")
    offer = [(o["name"], o["version"], o["licence"], o["url"], o.get("ours", "")) for o in cfg.get("offer", [])
             if a.package in o["packages"]]
    if a.binaries and a.package == "appimage":
        offer += offer_debs(a.binaries)
    offer += offer_crates(cfg)
    say("licence header check of the written archives")
    sh.verify_licence_headers(out)
    shutil.copyfile(os.path.join(SGW_PKG, cfg["mpl"]["licence_file"]), os.path.join(out, "LICENSE"))
    write_texts(sh, cfg, out, manifest, a.release, offer, bool(a.binaries))
    say("deny-list scan of every file written (archive members, patches and texts included)")
    final_deny_scan(sh, [out])
    if not a.keep_work:
        shutil.rmtree(work, ignore_errors=True)
    total = sum(os.path.getsize(os.path.join(r, f)) for r, _, fs in os.walk(out) for f in fs)
    say("done in %d s: %s, %.1f MB" % (time.time() - t0, out, total / 1e6))
    return 0


def final_deny_scan(sh, paths):
    repos = [expand(r["path"]) for r in sh.cfg["repo"]]
    pats, allow = ps.deny_patterns(sh.cfg, repos)
    nfiles, per_file, per_kind, per_kind_files, per_pat = ps.scan(paths, pats, allow)
    sh.report.deny = (nfiles, sum(per_file.values()))
    if per_file:
        print("source_ship: personal or machine-specific strings remain:")
        for f, n in per_file.most_common(40):
            print("   %4d  %s" % (n, f))
        for k, n in per_pat.most_common():
            print("   pattern %s: %d" % (k, n))
        raise SystemExit("source_ship: refused (deny-list hits; add a reviewed [[scrub]] rule or fix the source)")
    print("   %d files scanned, no hits" % nfiles)


def dry_run(cfg, package):
    tot = 0
    print("source for the %s package (uncompressed; zstd -%d shrinks it):" % (package, cfg["settings"]["zstd_level"]))
    for r in cfg["repo"]:
        path = expand(r["path"])
        if not os.path.isdir(path):
            print("  repo %-22s MISSING %s" % (r["name"], path))
            continue
        if r.get("changes_since"):
            n = len(git(path, "diff", "--binary", r["changes_since"], "HEAD", binary=True))
        else:
            n = len(git(path, "archive", "HEAD", *r.get("paths", []), binary=True))
        dirty = subprocess.run(["git", "-C", path, "diff", "--quiet", "HEAD", "--"] + r.get("paths", [])).returncode
        tot += n
        print("  repo %-22s %8.1f MB  %s%s" % (r["name"], n / 1e6, git(path, "rev-parse", "--short=12", "HEAD").strip(),
                                              "  DIRTY: refused" if dirty else ""))
    print("  total about %.0f MB before compression (other platforms' packaging files are left out)" % (tot / 1e6))
    return 0


def write_texts(sh, cfg, out, manifest, release, offer, scanned):
    vs, pkgs = tool_versions()
    rep = sh.report
    tmpl = open(os.path.join(os.path.dirname(HERE), "source_ship", "BUILD-%s.txt" % sh.package)).read()
    tmpl = tmpl.replace("@TOOLS@", "\n".join("  %-30s %s" % x for x in vs))
    tmpl = tmpl.replace("@PACKAGES@", "\n".join("  " + p for p in pkgs))
    tmpl = tmpl.replace("@RELEASE@", release or "(no release stamp)")
    open(os.path.join(out, "BUILD.txt"), "w").write(tmpl)
    with open(os.path.join(out, "MANIFEST.txt"), "w") as f:
        f.write("Serious Games Week %s: the source of the %s package\n" % (release, sh.package))
        f.write("strip_comments.py %s, source_ship.py, packaging/source_ship.toml\n\n" % sc.VERSION)
        f.write("sha256                                                            file  commit\n")
        for dest, commit in manifest:
            f.write("%s  %s  %s\n" % (sha256(dest), os.path.relpath(dest, out), commit))
    write_report(sh, out)
    lines = ["Serious Games Week %s: the source code of this package (%s)." % (release, sh.package), "",
             "src/*-src.tar.zst   the source we wrote (and the flight sim engine we ported), the committed source of each",
             "                    repository, comments removed except licence notices and BUILD: lines (PO 2026-12-17).",
             "                    THU_katrain-fork holds only our changes to KaTrain, as a patch against its upstream.",
             "                    Unpack them side by side: tar --zstd -xf <file>   (see BUILD.txt)",
             "BUILD.txt           how to build this package: every third-party dependency with its exact version, where",
             "                    to get it and the commands, then every build step in order",
             "MANIFEST.txt        the sha256 and commit of every archive",
             "STRIP_REPORT.txt    what the comment removal did to every file", "",
             "Licence", "-------"] + open(os.path.join(SGW_PKG, cfg["mpl"]["summary_file"])).read().splitlines()[2:] + ["",
             "Written offer for the corresponding source", "------------------------------------------",
             "This package contains the components below in binary form. Their licences (GPL, LGPL, MPL) require the",
             "source, or an offer of it, to come with the binaries. The licence texts are in the package's doc folders.",
             "The complete corresponding source of each is the upstream source at the exact version named, from the",
             "place named, together with our changes, which are in src/ (the patches named). For at least three years",
             "from this release, the Serious Games Week team will give a copy of that source to anyone who asks,",
             "at no more than the cost of making the copy. Contact: %s." % cfg["settings"]["offer_contact"], ""]
    for name, ver, lic, url, ours in offer:
        lines.append("  %s" % name)
        lines.append("      version %s; licence %s" % (ver, lic))
        lines.append("      %s" % url)
        if ours:
            lines.append("      our changes: %s (in src/)" % ours)
    if sh.package == "appimage" and not scanned:
        lines.append("  (the Ubuntu libraries the AppImage bundles are added here when the stage source is given the AppDir)")
    open(os.path.join(out, "README.txt"), "w").write("\n".join(lines) + "\n")


def write_report(sh, out):
    rep = sh.report
    by = {}
    for repo, path, status, lang, removed, lines, how in rep.files:
        key = status.split(" (")[0].split(":")[0]
        if status.startswith("excluded ("):
            key = status
        by[(repo, key)] = by.get((repo, key), 0) + 1
    with open(os.path.join(out, "STRIP_REPORT.txt"), "w") as f:
        f.write("Comment removal (strip_comments.py %s). Per repository and status: files\n" % sc.VERSION)
        for (repo, key), n in sorted(by.items()):
            f.write("  %-22s %-40s %6d\n" % (repo, key, n))
        f.write("\ncomments removed: %d (about %d lines)\n" % (sum(x[4] for x in rep.files), sum(x[5] for x in rep.files)))
        langs = {}
        for repo, path, status, lang, removed, lines, how in rep.files:
            if status == "stripped":
                k = (lang, how.split(" (")[0])
                langs[k] = langs.get(k, 0) + 1
        f.write("\nStripped files by language and the check that proved each one unchanged:\n")
        for (lang, how), n in sorted(langs.items()):
            f.write("  %-10s %6d  %s\n" % (lang, n, "rust_tokcmp (syn token streams)" if how == "batch check" and lang == "rust"
                                           else "julia Meta.parseall" if how == "batch check" else how))
        if rep.stats.get("rust"):
            st = rep.stats["rust"]
            f.write("  rust_tokcmp: %d files equal token for token apart from %d removed doc comments; %d also parse as\n"
                    "  whole files with syn; %d punctuation spacing changes\n"
                    % (st["files"], st["removed_docs"], st["parse"], st["spacing"]))
        f.write("\nDoc comments turned into #[doc] attributes: %d\n" % len(rep.converted))
        for repo, path, ln, attr in rep.converted:
            f.write("  %s:%s:%d  %s\n" % (repo, path, ln, attr[:100]))
        f.write("\nFiles shipped with their comments (a check failed or the lexer refused): %d\n" % len(rep.left))
        for repo, path, why in rep.left:
            f.write("  %s:%s  %s\n" % (repo, path, why[:200]))
        f.write("\nPatches (comments removed from added lines; new files stripped whole): %d\n" % len(rep.patches))
        for repo, path, n, how in rep.patches:
            f.write("  %s:%s  -%d  %s\n" % (repo, path, n, how))
        f.write("\nPersonal and machine-specific strings rewritten (source_ship.toml [[scrub]], in this order):\n")
        for k, (rx, to, why) in enumerate(sh.scrub):
            f.write("  rule %d -> %s: %d replacements in %d files (%d tests/tools/oracles, %d other)\n      %s\n" % (
                k + 1, to, sh.scrub_count[k], sh.scrub_files[(k, "test or tool")] + sh.scrub_files[(k, "other")],
                sh.scrub_files[(k, "test or tool")], sh.scrub_files[(k, "other")], why))
        f.write("\nLicence notices (MPL-2.0 on our code; source_ship.toml [mpl]): %d files checked in the archives\n" % rep.licence_check)
        for k, n in sorted(sh.mpl.items()):
            f.write("  %-45s %6d\n" % (k, n))
        f.write("  our files that keep another licence notice:\n")
        for repo, path in sh.mpl_foreign:
            f.write("    %s:%s\n" % (repo, path))
        f.write("\nRewritten at packaging time: %d\n" % len(rep.rewrites))
        for repo, path, why in rep.rewrites:
            f.write("  %s:%s  %s\n" % (repo, path, why))
        f.write("\nE-mail addresses left in the shipped source (none is the PO's; the run refuses that): %d\n" % len(rep.personal))
        for repo, path, n, kind, what, line in rep.personal:
            f.write("  %s:%s:%d  %s %s\n" % (repo, path, n, kind, what))
        f.write("\nEvery file:\n")
        for repo, path, status, lang, removed, lines, how in sorted(rep.files):
            f.write("  %s:%s  %s  %s  -%d\n" % (repo, path, lang, status, removed))


if __name__ == "__main__":
    sys.exit(main())
