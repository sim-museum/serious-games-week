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
OUT="${OUT:-${BOB_GATES_DIR:-$HOME/bob-gates}/bob_dialslots}"
TMO="${TMO:-420}"
CONTROL="${CONTROL:-0}"
mkdir -p "$OUT"
[ -x "$BOB" ] || { echo "no binary at $BOB" >&2; exit 2; }
POISON=""
[ "$CONTROL" = "1" ] && POISON="BOB_R37_REVERT=1"

log="$OUT/dialslots.log"
log2="$OUT/nohook.log"
echo "R3.7 — the logged-child close path  (CONTROL=$CONTROL)"

run_campaign() {
  ( cd "$GD" && timeout -k 5 -s KILL "$TMO" env \
      BOB_RUN_INIT=1 BOB_FRONTEND=1 BOB_OLE_DRAW=1 SDL_VIDEODRIVER=dummy \
      BOB_AUTOCLICK="1,1,#1000:0,1,1" \
      BOB_MAP_ACCEPTDIR=40 BOB_CAMPAIGN_FLY=30 BOB_CAMPFLY_GO=1 BOB_MAP_TIMER=8 \
      $1 BOB_SHOT=99999 "$BOB" ) >"$2" 2>&1
  echo $?
}
rc=$(run_campaign "BOB_R37_CLOSE=25 $POISON" "$log")
bob_kill_new
rc2=$(run_campaign "" "$log2")
bob_kill_new

fail=0
say() { printf '  %-44s %s\n' "$1" "$2"; }
if grep -aq "=== CRASH" "$log"; then
  say "no crash banner" "CRASHED — FAIL"; fail=1
  grep -a -A3 "=== CRASH" "$log" | head -6 | sed 's/^/      /'
else
  say "no crash banner" "yes"
fi
if grep -aq "CloseLoggedChild" "$log"; then say "no fault in CloseLoggedChild" "NAMED IN TRACE — FAIL"; fail=1
else say "no fault in CloseLoggedChild" "yes"; fi
if grep -aq "\[r37\] closing logged child" "$log"; then say "the close path was REACHED" "yes"
else say "the close path was REACHED" "NO — gate inconclusive"; fail=1; fi
if grep -aq "InThe3D=1" "$log2"; then say "campaign intact with hook off (run B)" "yes"
else say "campaign intact with hook off (run B)" "NO — FAIL"; fail=1; fi
[ $rc -ge 128 ] && { say "process exited without a signal" "signal $((rc-128)) — FAIL"; fail=1; } \
                || say "process exited without a signal" "yes"

echo "----------------------------------------"
if [ "$CONTROL" = "1" ]; then
  if [ "$fail" -eq 0 ]; then
    echo "CONTROL PASSED — THE GATE IS BROKEN, not the port."
    echo "  BOB_R37_REVERT=1 must reproduce the PO's SIGSEGV. If it does not, this gate proves nothing."
    exit 1
  fi
  echo "CONTROL OK: reverting the fix (pointer-as-index at MAINFRM.CPP:1795) reproduces the PO's"
  echo "            SIGSEGV on the same close path, so this gate is discriminating"
  exit 0
fi
[ "$fail" -eq 0 ] && { echo "PASS: the logged-child close path does not fault, and the campaign is intact"; exit 0; }
echo "FAIL: R3.7 is not fixed"; exit 1
