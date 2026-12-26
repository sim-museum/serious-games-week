#!/usr/bin/env bash
# SPDX-License-Identifier: MPL-2.0
# This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
# distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
. "$(dirname "${BASH_SOURCE[0]}")/bob_screen_guard.sh"
: "${BOB_PLAYER_DIR:=${BOB_GATES_DIR:-$HOME/bob-gates}/player}"; export BOB_PLAYER_DIR; mkdir -p "$BOB_PLAYER_DIR"
set -u
. "$(cd "$(dirname "$0")" && pwd)/bob_safe_kill.sh"
bob_snapshot_pids
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
BOB="${BOB:-$ROOT/build/bob}"
GD="${GD:-/home/user/sgl/TUE/BattleOfBritain/WP/drive_c/Program Files/Rowan Software/Battle Of Britain}"
OUT="${OUT:-${BOB_GATES_DIR:-$HOME/bob-gates}/bob_combat_soak}"
TMO="${TMO:-600}"
MIN_DISPATCHES="${MIN_DISPATCHES:-200000}"
mkdir -p "$OUT"
[ -x "$BOB" ] || { echo "no binary at $BOB" >&2; exit 2; }
if pgrep -x bob >/dev/null 2>&1; then
  echo "  REFUSING TO RUN: bob is already running (pid $(pgrep -x bob | tr '\n' ' '))."
  echo "  A stray process would fight this one for the run directory (cf. MA's S177)."
  exit 2
fi

log="$OUT/soak.log"
echo "combat soak — German Convoys campaign, ${TMO}s"
( cd "$GD" && timeout -k 5 -s KILL "$TMO" env \
    BOB_NOJOY=1 BOB_JOY=none BOB_RUN_INIT=1 BOB_FRONTEND=1 BOB_OLE_DRAW=1 SDL_VIDEODRIVER=dummy \
    BOB_AUTOCLICK="1,1,#1000:0,1,1" \
    BOB_MAP_ACCEPTDIR=40 BOB_CAMPAIGN_FLY=30 BOB_CAMPFLY_GO=1 BOB_MAP_TIMER=8 \
    BOB_TRACE_MOVECODE=1 BOB_TRACE_ACM=1 \
    BOB_SHOT=99999 BOB_SHOT_PATH="$OUT/soak.ppm" "$BOB" ) >"$log" 2>&1
bob_kill_new

fail=0

disp=$(grep -a "\[movecode\] after" "$log" | tail -1 | sed -n 's/.*after \([0-9]*\) dispatches.*/\1/p')
echo "  movecode dispatches: ${disp:-0}"
if [ "${disp:-0}" -ge "$MIN_DISPATCHES" ]; then
  echo "  the sim soaked (>= $MIN_DISPATCHES dispatches): yes"
else
  echo "  only ${disp:-0} dispatches — the sim did not soak, so nothing below is meaningful — FAIL"
  fail=1
fi

if grep -aq "=== CRASH: signal" "$log"; then
  echo "  $(grep -a '=== CRASH: signal' "$log" | head -1 | sed 's/^=== /CRASHED: /;s/ ===$//') — FAIL"
  grep -a "bob() \[0x" "$log" | head -6 | sed 's/.*\[\(0x[0-9a-f]*\)\].*/\1/' | while read -r a; do
    echo "      $a  $(addr2line -f -C -e "$BOB" "$a" 2>/dev/null | head -1)"
  done
  fail=1
else
  echo "  no crash over the soak: yes"
fi

hist=$(grep -a "\[movecode\] after" "$log" | tail -1 | sed 's/.*dispatches://;s/(.*//')
combat=$(grep -a "AirCombat ticks" "$log" | tail -1 | sed -n 's/.*ticks=\([0-9]*\).*/\1/p')
defence=$(grep -ac "DefenceManoeuvre calls" "$log")
echo "  movecodes seen:${hist:- none}"
echo "  AirCombat ticks: ${combat:-0}   DefenceManoeuvre samples: ${defence:-0}"
if [ "${combat:-0}" -gt 0 ]; then
  echo "  COMBAT REACHED — turn assertion 3 on and make this a real combat gate"
else
  echo "  ⚠ COMBAT NOT REACHED: no aircraft entered AUTO_COMBAT (63) in this run."
  echo "    The ACM decision tree is still untested code. This is a known gap (S201), not a"
  echo "    gate failure — see the header. Do not delete this line to make the output tidy."
  echo "    S206: this recipe cannot produce combat — the flight consumes the wall clock the"
  echo "    raid needs. GATE 7 shows the raid flying and the RAF tasked on the same binary."
fi

echo "----------------------------------------"
if [ "$fail" -eq 0 ]; then
  echo "PASS: the sim soaked ${disp:-0} dispatches with no crash (combat: ${combat:-0} ticks)"
else
  echo "FAIL"; exit 1
fi
