#!/bin/bash
# SPDX-License-Identifier: MPL-2.0
# This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
# distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
set -u
HERE="$(cd "$(dirname "$0")" && pwd)"
OUT="${1:?OUTDIR}"; mkdir -p "$OUT"
BIN="${BIN:-$HERE/../../../target/release/vancouver-ultimate}"
newer="$(find "$HERE/../../../crates" -name '*.rs' -newer "$BIN" -print -quit 2>/dev/null)"
[ -z "$newer" ] || { echo "breakaway_ring: $BIN is older than $newer: build it first" >&2; exit 2; }
export HOME="$OUT/home" XDG_CONFIG_HOME="$OUT/home/.config" VU_GODOT_SETTINGS=/nonexistent VU_NO_CALIB=1 VU_NO_PADS=1 VU_UI_LOG=1
mkdir -p "$HOME"
printf '[games]\nsave=false\n' > "$OUT/settings.cfg"
{ echo "200 pad 0 a tap"; for f in 400 600 800 1000 1200 1400 1600 1800 2000 2200 2400; do echo "$f pad 0 right tap"; echo "$((f + 100)) pad 0 a tap"; done; } > "$OUT/script.txt"
VU_SETTINGS="$OUT/settings.cfg" VU_INPUT_SCRIPT="$OUT/script.txt" VU_NET_APP=24 timeout -k 5 60 "$BIN" --practice=breakaway > "$OUT/run.log" 2>&1
fail=0
for c in red green; do
    if grep -q "^\[ring\] breakaway catch ring on #[0-9]*: $c" "$OUT/run.log"; then echo "ok   a $c ring round a catcher"; else echo "FAIL no $c ring"; fail=1; fi
done
if grep -q '^\[ring\] breakaway catch ring off' "$OUT/run.log"; then echo "ok   the ring goes again"; else echo "FAIL the ring never goes"; fail=1; fi
printf '200 pad 0 a tap\n' > "$OUT/hold.txt"
VU_SETTINGS="$OUT/settings.cfg" VU_INPUT_SCRIPT="$OUT/hold.txt" VU_NET_APP=16 timeout -k 5 60 "$BIN" --practice=breakaway > "$OUT/hold.log" 2>&1
for c in green red; do
    if grep -q "^\[ring\] live #[0-9]*: $c" "$OUT/hold.log"; then echo "ok   a live $c ring round a receiver"; else echo "FAIL no live $c ring"; fail=1; fi
done
sw="$(awk '/^\[ring\] live #/ { n = $3; c = $4; if (seen[n] == "green" && c == "red") { print n; exit } seen[n] = c }' "$OUT/hold.log")"
if [ -n "$sw" ]; then echo "ok   a receiver's ring turns red as a chaser closes in (${sw%:})"; else echo "FAIL no green-to-red switch"; fail=1; fi
bad_g="$(awk '/^\[ring\] live #/ { n = $3; c = $4; d = $7 + 0; if (c == "green" && (d < 2.0 || (seen[n] == "red" && d < 2.1995))) print n, d; seen[n] = c }' "$OUT/hold.log")"
flips="$(grep -c '^\[ring\] live #' "$OUT/hold.log")"
if [ -z "$bad_g" ]; then echo "ok   no green ring within 2.0 m, none back to green before 2.2 m ($flips colour changes)"; else echo "FAIL green too close: $bad_g"; fail=1; fi
exit $fail
