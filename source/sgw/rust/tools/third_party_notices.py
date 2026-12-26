#!/usr/bin/env python3
# SPDX-License-Identifier: MPL-2.0
# This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
# distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
"""Third-party notices for the Rust programs of ~/sgw/rust (PO 12-01: ship them in the AppImage).

    tools/third_party_notices.py OUT_DIR

Writes OUT_DIR/THIRD_PARTY_NOTICES.txt: every crate the workspace's dependency graph resolves for Linux x86_64 (the
workspace's own crates left out), each with its version, licence expression and source, then the licence and notice
files each crate ships (LICENSE*, LICENCE*, COPYING*, NOTICE*; identical texts printed once and referred to), then the
standard text of any licence a crate names without shipping a file. Also copies Slint's royalty-free licence as
OUT_DIR/LicenseRef-Slint-Royalty-free-2.0.md. Uses `cargo metadata` (offline) only; no other tool.
"""
import hashlib
import json
import os
import subprocess
import sys
from pathlib import Path

ROOT = Path(os.environ["NOTICES_ROOT"]) if os.environ.get("NOTICES_ROOT") else Path(__file__).resolve().parent.parent
TARGET = os.environ.get("NOTICES_TARGET") or "x86_64-unknown-linux-gnu"
PREFIXES = ("license", "licence", "copying", "notice", "unlicense")


def metadata():
    env = dict(os.environ)
    env.setdefault("CARGO_HOME", str(Path.home() / ".cargo"))
    env["PATH"] = str(Path(env["CARGO_HOME"]) / "bin") + os.pathsep + env.get("PATH", "")
    out = subprocess.run(
        ["cargo", "metadata", "--format-version", "1", "--offline", "--filter-platform", TARGET],
        cwd=ROOT, env=env, check=True, capture_output=True, text=True,
    ).stdout
    return json.loads(out)


def reachable(meta):
    """Package ids reachable from the workspace members through normal and build dependencies (not dev)."""
    nodes = {n["id"]: n for n in meta["resolve"]["nodes"]}
    seen, todo = set(), list(meta["workspace_members"])
    while todo:
        pid = todo.pop()
        if pid in seen:
            continue
        seen.add(pid)
        for d in nodes[pid]["deps"]:
            kinds = {k.get("kind") for k in d["dep_kinds"]}
            if kinds - {"dev"}:
                todo.append(d["pkg"])
    return seen - set(meta["workspace_members"])


def licence_files(manifest):
    d = Path(manifest).parent
    files = []
    for p in sorted(d.iterdir()):
        if p.is_file() and p.name.lower().startswith(PREFIXES):
            files.append(p)
    lic_dir = d / "LICENSES"
    if lic_dir.is_dir():
        files += sorted(p for p in lic_dir.iterdir() if p.is_file())
    return files


def main():
    if len(sys.argv) != 2:
        sys.exit(__doc__)
    out = Path(sys.argv[1])
    out.mkdir(parents=True, exist_ok=True)
    meta = metadata()
    pkgs = {p["id"]: p for p in meta["packages"]}
    ids = sorted(reachable(meta), key=lambda i: (pkgs[i]["name"], pkgs[i]["version"]))
    texts = {}
    shipped = {}
    lines = [
        "Third-party software in the Serious Games Week Rust programs",
        "=" * 61,
        "",
        "The Rust programs (sgw: the week menu, Kramnik chess, Go, pokerIQ; racer_coach) are built from the crates",
        "listed below. Each is used under the licence shown; where a crate offers a choice (\"A OR B\"), either applies.",
        "The user interface toolkit Slint is used under the Slint Royalty-free Desktop, Mobile, and Web Applications",
        "License 2.0 (LicenseRef-Slint-Royalty-free-2.0.md in this folder).",
        "",
        f"{len(ids)} crates.",
        "",
    ]
    for i in ids:
        p = pkgs[i]
        src = p.get("repository") or (p.get("source") or "")
        lines.append(f"{p['name']} {p['version']}  --  {p.get('license') or p.get('license_file') or 'see its files'}  --  {src}")
    lines += ["", "", "Licence and notice files shipped by the crates", "=" * 46, ""]
    for i in ids:
        p = pkgs[i]
        files = licence_files(p["manifest_path"])
        if not files:
            continue
        lines.append(f"--- {p['name']} {p['version']} ---")
        for f in files:
            try:
                t = f.read_text(encoding="utf-8", errors="replace").strip()
            except OSError:
                continue
            h = hashlib.sha256(t.encode()).hexdigest()
            if h in texts:
                lines.append(f"[{f.name}: the same text as {texts[h][0]}'s {texts[h][2]}]")
            else:
                texts[h] = (f"{p['name']} {p['version']}", t, f.name)
                lines += [f"[{f.name}]", t, ""]
            low = f.name.lower()
            for key, ident in (("apache", "Apache-2.0"), ("mit", "MIT"), ("bsd", "BSD"), ("zlib", "Zlib"), ("isc", "ISC"), ("unicode", "Unicode-3.0"), ("mpl", "MPL-2.0")):
                if key in low:
                    shipped.setdefault(ident, h)
        lines.append("")
    missing = []
    for i in ids:
        p = pkgs[i]
        if not licence_files(p["manifest_path"]):
            missing.append(f"{p['name']} {p['version']} ({p.get('license')})")
    if missing:
        lines += ["", "Crates that ship no licence file", "=" * 32,
                  "They are used under the licence their manifest names; its standard text is printed above where another",
                  "crate ships it (for example the Apache-2.0 and MIT texts).", ""]
        lines += missing
    (out / "THIRD_PARTY_NOTICES.txt").write_text("\n".join(lines) + "\n", encoding="utf-8")
    reg = Path(os.environ.get("CARGO_HOME", Path.home() / ".cargo")) / "registry" / "src"
    slint = [p for p in reg.glob("*/slint-1.*/LICENSES/LicenseRef-Slint-Royalty-free-2.0.md")]
    if not slint:
        sys.exit("Slint's royalty-free licence text not found in the cargo registry")
    (out / "LicenseRef-Slint-Royalty-free-2.0.md").write_bytes(sorted(slint)[-1].read_bytes())
    print(f"{out}/THIRD_PARTY_NOTICES.txt: {len(ids)} crates, {len(texts)} distinct licence texts, {len(missing)} without a file")


if __name__ == "__main__":
    main()
