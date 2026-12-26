#!/usr/bin/env bash
# SPDX-License-Identifier: MPL-2.0
# This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
# distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
HERE="$(cd "$(dirname "$0")/.." && pwd)"
ROOT="$(cd "$HERE/../.." && pwd)"
B="${1:-$ROOT/build64}"
PY="${PY:-$HOME/replaylab/.venv/bin/python}"
OUT="${OUT:-${TMPDIR:-/tmp}/rl5_gate}"
mkdir -p "$OUT"
python3 "$HERE/gate/gen_landing.py" "$OUT/land.acmi" || exit 2
rc=0
run() {
    n="$1"; f="$2"; shift 2
    "$B/SRC/replaylab/analysis_parity" "$f" "$@" > "$OUT/$n.cpp.txt" || { echo "$n: C++ failed"; rc=1; return; }
    "$PY" -I "$HERE/analysis_ref.py" "$f" "$@" > "$OUT/$n.py.txt" || { echo "$n: python failed"; rc=1; return; }
    echo "== $n"
    python3 "$HERE/analysis_compare.py" "$OUT/$n.cpp.txt" "$OUT/$n.py.txt" | tail -4 || rc=1
}
run land "$OUT/land.acmi"
for f in "$HOME"/ma-gates/replays/*.acmi; do [ -e "$f" ] && run "$(basename "$f" .acmi)" "$f"; done
exit $rc
