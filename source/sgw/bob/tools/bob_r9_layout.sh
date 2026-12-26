#!/usr/bin/env bash
# SPDX-License-Identifier: MPL-2.0
# This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
# distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
. "$(dirname "${BASH_SOURCE[0]}")/bob_screen_guard.sh"
: "${BOB_PLAYER_DIR:=${BOB_GATES_DIR:-$HOME/bob-gates}/player}"; export BOB_PLAYER_DIR; mkdir -p "$BOB_PLAYER_DIR"
set -u
. "$(cd "$(dirname "$0")" && pwd)/bob_safe_kill.sh"
bob_snapshot_pids
BOB="${BOB:-/home/user/bob/build/bob}"
GD="${GD:-/home/user/sgl/TUE/BattleOfBritain/WP/drive_c/Program Files/Rowan Software/Battle Of Britain}"
OUT="${OUT:-${BOB_GATES_DIR:-$HOME/bob-gates}/bob_r9_layout}"; mkdir -p "$OUT"
TMO="${TMO:-120}"
[ -x "$BOB" ] || { echo "no binary at $BOB" >&2; exit 2; }
fail=0
say(){ printf '  %-34s %s\n' "$1" "$2"; }
bad(){ say "$1" "$2"; fail=1; }

arm() {
  local label="$1" envv="$2" ex0="$3" ey0="$4" ex1="$5" ey1="$6"
  rm -f "$OUT/$label".*.ppm
  ( cd "$GD" && timeout -k 5 -s KILL "$TMO" env BOB_RUN_INIT=1 BOB_FRONTEND=1 BOB_OLE_DRAW=1 \
      BOB_FORCE_MODE=1920x1080 BOB_SHOT2D_EVERY=1 BOB_SHOT2D_PATH="$OUT/$label" $envv \
      "$BOB" ) > "$OUT/$label.log" 2>&1
  bob_kill_new
  local ppm; ppm=$(ls "$OUT/$label".*.ppm 2>/dev/null | head -1)
  if [ -z "$ppm" ]; then bad "$label: captured a frame" "NO -- see $OUT/$label.log"; return; fi
  local got; got=$(python3 - "$ppm" <<'PY'
import sys
f=open(sys.argv[1],'rb'); assert f.readline().strip()==b'P6'
l=f.readline()
while l.startswith(b'#'): l=f.readline()
w,h=map(int,l.split()); f.readline(); d=f.read(w*h*3)
x0,y0,x1,y1=w,h,-1,-1
for y in range(h):
    row=d[y*w*3:(y+1)*w*3]
    for x in range(w):
        if row[x*3] or row[x*3+1] or row[x*3+2]:
            if x<x0: x0=x
            if x>x1: x1=x
            if y<y0: y0=y
            if y>y1: y1=y
print("%d %d %d %d"%(x0,y0,x1+1,y1+1))
PY
)
  set -- $got
  if [ "$1" = "$ex0" ] && [ "$2" = "$ey0" ] && [ "$3" = "$ex1" ] && [ "$4" = "$ey1" ]; then
    say "$label: lit region" "($1,$2)-($3,$4) as expected"
  else
    bad "$label: lit region" "($1,$2)-($3,$4), expected ($ex0,$ey0)-($ex1,$ey1)"
  fi
}

echo "bob R9 -- 1920x1080 canvas placement, both options"
arm default ""                        448 156 1472  924
arm topleft "BOB_NO_CENTRE_UI=1"        0   0 1024  768
arm centre  "BOB_CENTRE_UI=1"  448 156 1472  924
arm scale   "BOB_SCALE_UI=1"   240   0 1680 1080
echo "----------------------------------------"
[ "$fail" -eq 0 ] && { echo "PASS: all three placements are pixel-correct"; exit 0; }
echo "FAIL"; exit 1
