#!/bin/bash
# SPDX-License-Identifier: MPL-2.0
# This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
# distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
set -u
HERE="$(cd "$(dirname "$0")" && pwd)"
OUT="${1:?OUTDIR}"; mkdir -p "$OUT"
BIN="${BIN:-$HERE/../../../target/release/vancouver-ultimate}"
newer="$(find "$HERE/../../../crates" -name '*.rs' -newer "$BIN" -print -quit 2>/dev/null)"
[ -z "$newer" ] || { echo "menu_two_pads: $BIN is older than $newer: build it first" >&2; exit 2; }
export HOME="$OUT/home" XDG_CONFIG_HOME="$OUT/home/.config" VU_GODOT_SETTINGS=/nonexistent VU_PERSIST=1 VU_NO_CALIB=1 VU_UI_LOG=1
mkdir -p "$HOME"
printf '[games]\nsave=false\n[play]\ntwo_pads=true\n[controls]\nkeyboard=true\n' > "$OUT/base.cfg"
printf '300 key Enter tap\n400 log practice\n' > "$OUT/practice.txt"
printf '300 key Down tap\n360 key Enter tap\n900 log pickup\n' > "$OUT/pickup.txt"
printf '300 key Enter tap\n360 key Down tap\n400 key Down tap\n460 key Enter tap\n600 key Enter tap\n900 log drill\n' > "$OUT/drill.txt"
fail=0
run() {
    local d="$OUT/$1_$2_$3"; mkdir -p "$d"; cp "$OUT/base.cfg" "$d/settings.cfg"
    env $([ "$2" = none ] && echo VU_FIXES=none) $([ "$3" = nopad ] && echo VU_NO_PADS=1) VU_SETTINGS="$d/settings.cfg" \
        VU_NET_APP=10 VU_INPUT_SCRIPT="$OUT/$1.txt" timeout -k 5 60 "$BIN" > "$d.log" 2>&1
}
expect() {
    if grep -q "$2" "$OUT/$1.log"; then got=yes; else got=no; fi
    if [ "$got" = "$3" ]; then echo "ok   $1: '$2' $3"; else echo "FAIL $1: '$2' expected $3"; fail=1; fi
}
for p in nopad pads; do
    run practice none $p; run practice all $p
    expect practice_none_$p 'page=levels' no
    expect practice_all_$p 'page=levels sel=ttb .*note=Two game pads is on' yes
done
run pickup none nopad; run pickup all nopad
expect pickup_none_nopad '\[scene\] pickup=true' no
expect pickup_all_nopad '\[scene\] pickup=true' yes
for p in nopad pads; do
    run drill none $p; run drill all $p
    expect drill_none_$p 'session="Defence 1' no
    expect drill_all_$p '\[own f=900\] drill .*practice="defence_drill" session="Defence 1' yes
done
exit $fail
