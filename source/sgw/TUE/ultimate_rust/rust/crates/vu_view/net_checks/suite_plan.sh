#!/bin/bash
# SPDX-License-Identifier: MPL-2.0
# This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
# distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
set -u
HERE="$(cd "$(dirname "$0")" && pwd)"
OUT="${1:?OUTDIR}"; mkdir -p "$OUT"
BIN="${BIN:-$HERE/../../../target/release/vancouver-ultimate}"
newer="$(find "$HERE/../../../crates" -name '*.rs' -newer "$BIN" -print -quit 2>/dev/null)"
[ -z "$newer" ] || { echo "suite_plan: $BIN is older than $newer: build it first" >&2; exit 2; }
export HOME="$OUT/home" XDG_CONFIG_HOME="$OUT/home/.config" VU_GODOT_SETTINGS=/nonexistent VU_PERSIST=1 VU_NO_CALIB=1 \
    VU_UI_LOG=1 VU_NET_LOG=1 VU_CARD=1 VU_NO_PADS=1
mkdir -p "$HOME"
printf '[games]\nsave=false\n[play]\ntwo_pads=true\n[controls]\nkeyboard=true\n' > "$OUT/plain.cfg"
printf '[games]\nsave=false\n[play]\ntwo_pads=true\n[controls]\nkeyboard=true\nbindings="{\\"a\\": {\\"button\\": 2}, \\"b\\": {\\"button\\": 3}, \\"x\\": {\\"button\\": 1}, \\"y\\": {\\"button\\": 0}}"\n' > "$OUT/turned.cfg"
seat() { printf '{"index":%s,"kind":"%s","device":"%s","screen":0,"name":"%s"}' "$1" "$2" "$3" "$4"; }
plan() { printf '{"game":"ultimate","mode":"local","seats":[%s,%s],"address":"","port":0,"password":"","name":"test","extra":[]}' "$1" "$2"; }
PAD_PLAN="$(plan "$(seat 0 here gilrs:0 test)" "$(seat 1 ai '' '')")"
KB_PLAN="$(plan "$(seat 0 here keyboard test)" "$(seat 1 ai '' '')")"
printf '300 pad 0 down tap\n360 pad 0 a tap\n900 log pickup\n' > "$OUT/pad_a.txt"
printf '300 pad 0 down tap\n360 pad 0 x tap\n900 log pickup\n' > "$OUT/pad_x.txt"
printf '300 log start\n' > "$OUT/idle.txt"
run() {
    local d="$OUT/$1"; mkdir -p "$d"; cp "$OUT/$2.cfg" "$d/settings.cfg"
    env ${5:+VU_FIXES=$5} ${3:+SGW_PLAN="$3"} VU_SETTINGS="$d/settings.cfg" VU_NET_APP=9 VU_INPUT_SCRIPT="$OUT/$4.txt" \
        timeout -k 5 60 "$BIN" > "$d.log" 2>&1
}
fail=0
expect() {
    if grep -q "$2" "$OUT/$1.log"; then got=yes; else got=no; fi
    if [ "$got" = "$3" ]; then echo "ok   $1: $4"; else echo "FAIL $1: $4 ('$2' expected $3)"; fail=1; fi
}
first_ui() { grep -m1 '^\[ui\]' "$OUT/$1.log"; }
run noplan plain "" idle
expect noplan '^\[ui\] .*menu=true page=main' yes "the menu is open at the start"
run noplan_none plain "" idle none
expect noplan_none '^\[ui\] .*menu=true page=main' yes "the menu is open at the start (fixes off: port parity)"
run padplan plain "$PAD_PLAN" pad_a
expect padplan '^\[suite\] local plan: 1 here (gilrs:0), keyboard=false' yes "the suite's pad seat turns keyboard mode off"
expect padplan '^\[ui\] .*menu=true page=main .*kb=false' yes "the menu at the start, with the pad's controls"
expect padplan '\[lobby\]' no "Pickup does not open the sign-in again"
expect padplan '\[scene\] pickup=true' yes "the pad's A starts Pickup"
expect padplan 'card: .*(pad controls' yes "the card shows the pad's controls"
run kbplan plain "$KB_PLAN" idle
expect kbplan '^\[suite\] local plan: 1 here (keyboard), keyboard=true' yes "a keyboard seat keeps the keyboard's controls"
run turned turned "$PAD_PLAN" pad_x
expect turned 'foot_a=X note=Your pad.s buttons are bound in another order: X chooses, Y goes back' yes "the menu says X chooses"
expect turned '\[scene\] pickup=true' yes "the pad's X (the game's A) starts Pickup"
run turned_none turned "$PAD_PLAN" pad_x none
expect turned_none 'foot_a=X' no "fixes off: the hint says A (the original)"
expect turned_none 'foot_a=A' yes "fixes off: the hint says A (the original)"
exit $fail
