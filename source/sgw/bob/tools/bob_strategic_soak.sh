#!/usr/bin/env bash
# SPDX-License-Identifier: MPL-2.0
# This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
# distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
. "$(dirname "${BASH_SOURCE[0]}")/bob_screen_guard.sh"
: "${BOB_PLAYER_DIR:=${BOB_GATES_DIR:-$HOME/bob-gates}/player}"; export BOB_PLAYER_DIR; mkdir -p "$BOB_PLAYER_DIR"
set -u
. "$(cd "$(dirname "$0")" && pwd)/bob_safe_kill.sh"
. "$(cd "$(dirname "$0")" && pwd)/bob_use_scratch.sh"
bob_snapshot_pids
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
BOB="${BOB:-$ROOT/build/bob}"
GD="${GD:-/home/user/sgl/TUE/BattleOfBritain/WP/drive_c/Program Files/Rowan Software/Battle Of Britain}"
OUT="${OUT:-${BOB_GATES_DIR:-$HOME/bob-gates}/bob_strategic_soak}"
STARVE="${STARVE:-0}"
if [ "$STARVE" = "1" ]; then TMO="${TMO:-420}"; FF="${FF:-8}"; MIN_DISP="${MIN_DISP:-0}"
                            FLY="BOB_CAMPAIGN_FLY=30 BOB_CAMPFLY_GO=1"
else                         TMO="${TMO:-300}"; FF="${FF:-8}"; MIN_DISP="${MIN_DISP:-3000}"
                            FLY=""; fi
mkdir -p "$OUT"
[ -x "$BOB" ] || { echo "no binary at $BOB" >&2; exit 2; }


log="$OUT/strategic.log"
echo "strategic soak -- German Convoys campaign, ${TMO}s at BOB_MAP_TIMER=$FF$([ "$STARVE" = 1 ] && echo '  [NEGATIVE CONTROL: S204 recipe, flight takes the wall clock]')"
( cd "$GD" && timeout -k 5 -s KILL "$TMO" env \
    BOB_RUN_INIT=1 BOB_FRONTEND=1 BOB_OLE_DRAW=1 SDL_VIDEODRIVER=dummy \
    BOB_AUTOCLICK="1,1,#1000:0,1,1" \
    BOB_MAP_ACCEPTDIR=40 BOB_MAP_TIMER="$FF" $FLY \
    BOB_TRACE_SAGWP=1 BOB_TRACE_DETECT=1 \
    BOB_SHOT=99999 BOB_SHOT_PATH="$OUT/soak.ppm" "$BOB" ) >"$log" 2>&1
bob_kill_new

fail=0
red() { echo "  $1 -- FAIL"; fail=1; }

disp=$(grep -a "^\[detect\] dispatches=" "$log" | tail -1 | sed -n 's/.*dispatches=\([0-9]*\).*/\1/p')
echo "  1. MoveAllSAGs dispatches: ${disp:-0} (need >= $MIN_DISP)"
[ "${disp:-0}" -ge "$MIN_DISP" ] || red "the sim did not soak, so nothing below is meaningful"

lwwp=$(grep -a "\[sagwp\] execute" "$log" | grep -ac "attackmethod=1[0-9]")
echo "  2. LW-raid waypoint executions: $lwwp (need >= 5; S204 measured 0)"
[ "$lwwp" -ge 5 ] || red "the LW raid executed no waypoints"

maxst=$(grep -a "\[sagwp\] execute" "$log" | grep -a "attackmethod=1[0-9]" \
        | sed -n 's/.* status=\([0-9]*\) .*/\1/p' | sort -n | tail -1)
echo "  3. highest LW squadron status: ${maxst:-0} (need >= 15 = PS_INCOMING; PS_FORMING is 14)"
[ "${maxst:-0}" -ge 15 ] || red "the raid never left PS_FORMING"

if grep -aq "\[intercept\] FIRST CALL" "$log"; then
  echo "  4. SetRAFIntercept reached: yes -- $(grep -a '\[intercept\] FIRST CALL' "$log" | head -1 | sed 's/.*FIRST CALL //')"
else
  echo "  4. SetRAFIntercept reached: NO"; red "the RAF is never tasked to intercept"
fi

icept=$(grep -a "^\[detect\]   pack=" "$log" | grep -ac "attackmethod=1  ")
echo "  5. AM_INTERCEPT package sightings in the census: $icept (need >= 1)"
[ "$icept" -ge 1 ] || red "no RAF interceptor package was ever created"

if grep -aq "=== CRASH: signal" "$log"; then
  echo "  6. $(grep -a '=== CRASH: signal' "$log" | head -1 | sed 's/^=== /CRASHED: /;s/ ===$//')"
  grep -a "bob() \[0x" "$log" | head -6 | sed 's/.*\[\(0x[0-9a-f]*\)\].*/\1/' | while read -r a; do
    echo "        $a  $(addr2line -f -C -e "$BOB" "$a" 2>/dev/null | head -1)"
  done
  red "crashed during the soak"
else
  echo "  6. no crash over the soak: yes"
fi

echo "----------------------------------------"
if [ "$STARVE" = "1" ]; then
  if [ "$fail" -ne 0 ]; then echo "CONTROL OK: starved of game time, the gate fails (this is what S204 measured)"; exit 0
  else echo "CONTROL BROKEN: the gate passed even when starved -- it is not testing what it claims"; exit 1; fi
fi
if [ "$fail" -eq 0 ]; then
  echo "PASS: the raid flew its route ($lwwp waypoint executions, status $maxst), the RAF was tasked, $icept interceptor sighting(s)"
else
  echo "FAIL"; exit 1
fi
