#!/bin/bash
# SPDX-License-Identifier: MPL-2.0
# This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
# distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
set -u
HERE="$(cd "$(dirname "$0")" && pwd)"
OUT="${1:?OUTDIR}"; mkdir -p "$OUT"
BIN="${BIN:-$HERE/../../../target/release/vancouver-ultimate}"
newer="$(find "$HERE/../../../crates" -name '*.rs' -newer "$BIN" -print -quit 2>/dev/null)"
[ -z "$newer" ] || { echo "lobby_pick: $BIN is older than $newer: build it first" >&2; exit 2; }
export HOME="$OUT/home" XDG_CONFIG_HOME="$OUT/home/.config" VU_GODOT_SETTINGS=/nonexistent VU_PERSIST=1 VU_NO_CALIB=1
mkdir -p "$HOME"
printf '[games]\nsave=false\n[controls]\nkeyboard=true\nlocal_groups=0\n' > "$OUT/settings.cfg"
cat > "$OUT/script.txt" <<'EOF'
300 pad 0 down tap
360 pad 0 a tap
480 pad 0 a tap
540 pad 0 start tap
800 pad 0 axis ly 1.0
810 pad 0 axis ly 0
900 pad 0 a tap
960 log took
1000 pad 0 start tap
1100 pad 0 a tap
1150 pad 0 a tap
1600 log ready
1700 pad 0 axis lx 1.0
2600 log steer
2610 pad 0 axis lx 0
EOF
VU_NO_PADS=1 VU_NET_LOG=1 VU_SETTINGS="$OUT/settings.cfg" VU_NET_APP=28 VU_INPUT_SCRIPT="$OUT/script.txt" \
    timeout -k 5 70 "$BIN" > "$OUT/run.log" 2>&1
fail=0
expect() {
    if grep -q "$1" "$OUT/run.log"; then echo "ok   $2"; else echo "FAIL $2 ('$1' not in run.log)"; fail=1; fi
}
expect '\[lobby\] mode local .*"here:keyboard", "here:pad0"\] trouble \[\] -> accept' "the lobby starts with two seats here"
expect '\[pick f=.*picking=true mode=pickup' "the seat pick opens"
expect '\[pick f=.*pick start: .*seats=1' "the pick's player becomes a seat"
x() { grep "\[pick f=.*\] $1:" "$OUT/run.log" | head -1 | sed -nE 's/.*plays true #[0-9]+ at \((-?[0-9.]+),.*/\1/p'; }
a="$(x ready)"; b="$(x steer)"
if [ -n "$a" ] && [ -n "$b" ] && awk -v a="$a" -v b="$b" 'BEGIN { exit !(b - a > 5) }'; then
    echo "ok   the pad steers its player (x $a -> $b)"
else
    echo "FAIL the pad steers its player (x '$a' -> '$b')"; fail=1
fi
exit $fail
