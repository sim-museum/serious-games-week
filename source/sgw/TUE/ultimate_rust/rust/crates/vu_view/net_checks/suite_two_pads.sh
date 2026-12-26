#!/bin/bash
# SPDX-License-Identifier: MPL-2.0
# This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
# distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
set -u
HERE="$(cd "$(dirname "$0")" && pwd)"
OUT="${1:?OUTDIR}"; mkdir -p "$OUT"
BIN="${BIN:-$HERE/../../../target/release/vancouver-ultimate}"
newer="$(find "$HERE/../../../crates" -name '*.rs' -newer "$BIN" -print -quit 2>/dev/null)"
[ -z "$newer" ] || { echo "suite_two_pads: $BIN is older than $newer: build it first" >&2; exit 2; }
export HOME="$OUT/home" XDG_CONFIG_HOME="$OUT/home/.config" VU_GODOT_SETTINGS=/nonexistent VU_PERSIST=1 VU_NO_CALIB=1 \
    VU_UI_LOG=1 VU_NET_LOG=1 VU_NO_PADS=1
mkdir -p "$HOME"
printf '[games]\nsave=false\n[controls]\nkeyboard=true\n' > "$OUT/settings.cfg"
seat() { printf '{"index":%s,"kind":"here","device":"gilrs:%s","screen":0,"name":"%s"}' "$1" "$2" "$3"; }
plan() { printf '{"game":"ultimate","mode":"local","seats":[%s,%s],"address":"","port":0,"password":"","name":"x","extra":[]}' "$(seat 0 "$1" Light)" "$(seat 1 "$2" Dark)"; }
cat > "$OUT/script.txt" <<'EOF'
300 pad 1 down tap
360 pad 1 a tap
800 pad 1 a tap
850 pad 0 axis ly -1.0
860 pad 0 axis ly 0
870 pad 0 axis lx 1.0
875 pad 0 axis lx 0
880 pad 0 axis ly 1.0
885 pad 0 axis ly 0
890 pad 0 axis lx -1.0
895 pad 0 axis lx 0
900 pad 0 a tap
960 log took
1000 pad 1 start tap
1100 pad 1 a tap
1120 pad 0 a tap
1150 pad 1 a tap
1170 pad 0 a tap
1600 log ready
1700 pad 1 axis lx 1.0
2600 log steer
2610 pad 1 axis lx 0
EOF
run() {
    VU_SETTINGS="$OUT/settings.cfg" SGW_PLAN="$(plan "$2" "$3")" VU_NET_APP=28 VU_INPUT_SCRIPT="$OUT/script.txt" \
        timeout -k 5 70 "$BIN" > "$OUT/$1.log" 2>&1
}
fail=0
ok() { echo "ok   $1"; }
bad() { echo "FAIL $1"; fail=1; }
x() { grep "\[pick f=.*\] $2:" "$OUT/$1.log" | head -1 | sed -nE "s/.*=$3 pick [^|]* plays true #[0-9]+ at \((-?[0-9.]+),.*/\1/p"; }
moved() { [ -n "$1" ] && [ -n "$2" ] && awk -v a="$1" -v b="$2" 'BEGIN { exit !(b - a > 5) }'; }
still() { [ -n "$1" ] && [ -n "$2" ] && awk -v a="$1" -v b="$2" 'BEGIN { d = b - a; exit !(d < 1 && d > -1) }'; }
check() {
    run "$1" "$2" "$3"
    if grep -q "^\[suite\] pads: the plan's gilrs \[$2, $3\] are devices \[$2, $3\]: pad 1 = device $2, pad 2 = device $3" "$OUT/$1.log"; then
        ok "$1: the Light seat's gilrs:$2 is pad 1, the Dark seat's gilrs:$3 pad 2"
    else bad "$1: the pads as the plan has them"; fi
    if grep -q '\[pick f=.*pick start: .*seats=2' "$OUT/$1.log"; then ok "$1: both pads' players are seats"; else bad "$1: both pads' players are seats"; fi
    if grep -q '\[pick f=.*pick start: .*=pad1 pick 0/.*=pad2 pick 1/' "$OUT/$1.log"; then
        ok "$1: pad 1 took a Light player and pad 2 a Dark one"
    else bad "$1: pad 1 took a Light player and pad 2 a Dark one"; fi
    local a b c d
    a="$(x "$1" ready "$4")"; b="$(x "$1" steer "$4")"; c="$(x "$1" ready "$5")"; d="$(x "$1" steer "$5")"
    if moved "$a" "$b"; then ok "$1: scripted pad 1 steers $4's player (x $a -> $b)"; else bad "$1: scripted pad 1 steers $4's player (x '$a' -> '$b')"; fi
    if still "$c" "$d"; then ok "$1: $5's player stays (x $c -> $d)"; else bad "$1: $5's player stays (x '$c' -> '$d')"; fi
}
check light_on_1 1 0 pad1 pad2
check light_on_0 0 1 pad2 pad1
exit $fail
