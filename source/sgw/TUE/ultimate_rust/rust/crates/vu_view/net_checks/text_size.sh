#!/bin/bash
# SPDX-License-Identifier: MPL-2.0
# This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
# distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
set -u
HERE="$(cd "$(dirname "$0")" && pwd)"
OUT="${1:?OUTDIR}"; mkdir -p "$OUT"
BIN="${BIN:-$HERE/../../../target/release/vancouver-ultimate}"
newer="$(find "$HERE/../../../crates" -name '*.rs' -newer "$BIN" -print -quit 2>/dev/null)"
[ -z "$newer" ] || { echo "text_size: $BIN is older than $newer: build it first" >&2; exit 2; }
export HOME="$OUT/home" XDG_CONFIG_HOME="$OUT/home/.config" VU_GODOT_SETTINGS=/nonexistent VU_PERSIST=1 VU_NO_CALIB=1 VU_NO_PADS=1 VU_UI_LOG=1
mkdir -p "$HOME"
printf '[games]\nsave=false\n' > "$OUT/settings.cfg"
{ echo "120 key Equal tap ctrl"; echo "200 key Equal tap ctrl"; echo "280 key Minus tap ctrl"; echo "360 key 0 tap ctrl"
  echo "520 key Equal tap"; echo "600 key KP_Subtract tap"
  f=660; for i in 1 2 3 4 5 6 7 8; do echo "$f key Down tap"; f=$((f + 20)); done
  echo "860 key Enter tap"; echo "940 key Right tap"; echo "1020 key Left tap"; echo "1100 key Left tap"
  f=1180; for i in 1 2 3 4 5 6; do echo "$f key Equal tap ctrl"; f=$((f + 60)); done; } > "$OUT/keys.txt"
VU_SETTINGS="$OUT/settings.cfg" VU_INPUT_SCRIPT="$OUT/keys.txt" VU_NET_APP=16 timeout -k 5 60 "$BIN" > "$OUT/run.log" 2>&1
fail=0
got="$(grep '^\[text\]' "$OUT/run.log" | sed -E 's/^\[text\] size ([0-9]+)% allowed ([0-9]+)%.*/\1\/\2/' | tr '\n' ' ')"
want="110/110 120/120 110/110 100/100 110/110 100/100 110/110 100/100 90/90 100/100 110/110 120/120 130/130 140/136 150/136 "
if [ "$got" = "$want" ]; then echo "ok   the sizes step as asked, the window showing at most 136 % ($got)"; else echo "FAIL sizes: got '$got' want '$want'"; fail=1; fi
if grep -q "page=settings sel=text_size label='100%   Ctrl + / Ctrl −'" "$OUT/run.log"; then echo "ok   Settings has the Text size row"; else echo "FAIL no Text size row"; fail=1; fi
if grep -q "label='150%  (this window shows 136%)" "$OUT/run.log"; then echo "ok   the row says what the window shows"; else echo "FAIL the row does not say what the window shows"; fail=1; fi
if grep -q '^text_scale=1.5$' "$OUT/settings.cfg"; then echo "ok   saved (text_scale=1.5)"; else echo "FAIL not saved"; fail=1; fi
printf '100 log start\n' > "$OUT/start.txt"
VU_SETTINGS="$OUT/settings.cfg" VU_INPUT_SCRIPT="$OUT/start.txt" VU_NET_APP=4 timeout -k 5 60 "$BIN" > "$OUT/again.log" 2>&1
if grep -q '^\[text\] start 150%' "$OUT/again.log"; then echo "ok   read back at the start"; else echo "FAIL not read back"; fail=1; fi
exit $fail
