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
. "$(cd "$(dirname "$0")" && pwd)/bob_use_scratch.sh"
GD="${GD:-/home/user/sgl/TUE/BattleOfBritain/WP/drive_c/Program Files/Rowan Software/Battle Of Britain}"
OUT="${OUT:-$HOME/bob-gates/bob_replay_record}"
TMO="${TMO:-120}"
MINBYTES="${MINBYTES:-2000}"
CONTROL="${CONTROL:-0}"
mkdir -p "$OUT"
[ -x "$BOB" ] || { echo "no binary at $BOB" >&2; exit 2; }
if pgrep -x bob >/dev/null 2>&1; then
  echo "  REFUSING TO RUN: bob is already running (pid $(pgrep -x bob | tr '\n' ' '))."; exit 2
fi
fail=0
say(){ printf '  %-46s %s\n' "$1" "$2"; }
bad(){ say "$1" "$2"; fail=1; }

REC="$GD/VIDEOS/replay.dat"
echo "bob replay record — fly, arm the gun camera, expect a recording"
[ "$CONTROL" = 1 ] && echo "   [NEGATIVE CONTROL: no BOB_GUNCAM, nothing arms; assertions 2-4 MUST go RED]"
rm -f "$REC"
log="$OUT/fly.log"
( cd "$GD" && timeout -k 5 -s KILL "$TMO" env \
    BOB_RUN_INIT=1 BOB_DRIVE_C="${BOB_DRIVE_C:-/home/user/sgl/TUE/BattleOfBritain/WP/drive_c}" \
    BOB_BOOT_FRONTEND=1 BOB_TRACE_RECLOG=1 \
    $([ "$CONTROL" = 1 ] || echo BOB_GUNCAM=1) \
    "$BOB" ) >"$log" 2>&1
bob_kill_new

if grep -aq "View3d interactive" "$log"; then say "flight launched" "yes"
else bad "flight launched" "NO — nothing below is meaningful"; fi

if grep -aq "StartRecordFlag branch TAKEN" "$log"; then say "recorder armed" "yes"
else bad "recorder armed" "NO"; fi

if grep -aq "OpenRecordLog:.*handle=ok" "$log"; then
  say "OpenRecordLog succeeded" "$(grep -a 'OpenRecordLog:' "$log" | head -1 | sed "s/.*file='\([^']*\)'.*/\1/")"
else bad "OpenRecordLog succeeded" "NO"; fi

sz=$(stat -c%s "$REC" 2>/dev/null || echo 0)
if [ "${sz:-0}" -ge "$MINBYTES" ]; then say "recording written" "$sz bytes"
else bad "recording written" "only ${sz:-0} bytes (need >= $MINBYTES)"; fi

echo "----------------------------------------"
if [ "$CONTROL" = 1 ]; then
  if [ "$fail" -ne 0 ]; then echo "CONTROL OK: unarmed, nothing recorded, and the assertions fired"; exit 0
  else echo "CONTROL FAILED: nothing was armed yet everything passed — the assertions are asleep"; exit 1; fi
fi
if [ "$fail" -eq 0 ]; then echo "PASS: BoB flew, armed the recorder, and wrote a $sz-byte recording"
else echo "FAIL"; exit 1; fi
