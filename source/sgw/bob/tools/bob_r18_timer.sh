#!/usr/bin/env bash
# SPDX-License-Identifier: MPL-2.0
# This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
# distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
. "$(dirname "${BASH_SOURCE[0]}")/bob_screen_guard.sh"
: "${BOB_PLAYER_DIR:=${BOB_GATES_DIR:-$HOME/bob-gates}/player}"; export BOB_PLAYER_DIR; mkdir -p "$BOB_PLAYER_DIR"
set -u
. "$(cd "$(dirname "$0")" && pwd)/bob_use_scratch.sh"
GD="${GD:-/home/user/sgl/TUE/BattleOfBritain/WP/drive_c/Program Files/Rowan Software/Battle Of Britain}"
BOB=${BOB:-/home/user/bob/build/bob}; OUT=${BOB_GATES_DIR:-$HOME/bob-gates}/bob_r18; mkdir -p "$OUT"; SECS=${SECS:-90}
arm() {
  ( cd "$GD" && timeout -k 5 -s KILL "$SECS" env BOB_RUN_INIT=1 BOB_DRIVE_C="$BOB_DRIVE_C" \
      BOB_BOOT_FRONTEND=1 BOB_TRACE_TIMER=1 $2 "$BOB" ) > "$OUT/$1.log" 2>&1
  local last; last=$(grep -a "^\[timer\] id=1 " "$OUT/$1.log" | tail -1)
  [ -z "$last" ] && { echo "  INCONCLUSIVE: the $1 arm produced no timer report -- it never ran the move cycle"; exit 2; }
  PERIOD=$(echo "$last" | sed -n 's/.*-> \([0-9.]*\) ms\/period.*/\1/p')
  FIRED=$(echo  "$last" | sed -n 's/.*fired=\([0-9]*\) .*/\1/p')
  echo "  $1: $FIRED periods, $PERIOD ms/period (nominal 40)"
}
echo "R18 -- move-timer schedule, ${SECS}s per arm"
arm legacy "BOB_TIMER_SLICES=1"; LEG=$PERIOD
arm fixed  "";                   FIX=$PERIOD
echo "----------------------------------------"
awk -v l="$LEG" -v f="$FIX" 'BEGIN{
  if (l < 40.25) { print "FAIL/RETHINK: the control did NOT drift ("l" ms) -- the premise is wrong"; exit 1 }
  if (f > 40.10 || f < 39.90) { print "FAIL: the fixed arm is "f" ms/period, off the 40 ms nominal"; exit 1 }
  printf "PASS: control drifts to %s ms/period (%.2f%% slow); the absolute deadline holds %s\n", l, (l-40)/40*100, f
}'
