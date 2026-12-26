#!/usr/bin/env bash
# SPDX-License-Identifier: MPL-2.0
# This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
# distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
. "$(dirname "${BASH_SOURCE[0]}")/bob_screen_guard.sh"
: "${BOB_PLAYER_DIR:=${BOB_GATES_DIR:-$HOME/bob-gates}/player}"; export BOB_PLAYER_DIR; mkdir -p "$BOB_PLAYER_DIR"
set -u
. "$(cd "$(dirname "$0")" && pwd)/bob_safe_kill.sh"
bob_snapshot_pids
ROOT="/home/user/bob"
BOB="${BOB:-$ROOT/build/bob}"
PROBE="${PROBE:-/tmp/dplay_probe}"
GD="${GD:-/home/user/sgl/TUE/BattleOfBritain/WP/drive_c/Program Files/Rowan Software/Battle Of Britain}"
OUT="${OUT:-${BOB_GATES_DIR:-$HOME/bob-gates}/bob_mp_uijoin}"
CONTROL="${CONTROL:-0}"
export BOB_DPLAY_PORT="${BOB_DPLAY_PORT:-47624}"
mkdir -p "$OUT"
[ -x "$BOB" ] || { echo "no binary at $BOB" >&2; exit 2; }
[ -x "$PROBE" ] || { echo "no probe at $PROBE -- run tools/bob_mp_packet.sh first" >&2; exit 2; }

echo "bob R7.1 -- the JOIN screen lists a hosted session  (CONTROL=$CONTROL)"

hostpid=""
if [ "$CONTROL" != "1" ]; then
  "$PROBE" hostloop >"$OUT/host.log" 2>&1 &
  hostpid=$!
  sleep 2
  grep -aq "hosting as pid" "$OUT/host.log" && echo "  host is up" || echo "  host did not report -- continuing anyway"
else
  echo "  NEGATIVE CONTROL: no host started"
fi
trap '[ -n "$hostpid" ] && kill -9 $hostpid 2>/dev/null; wait $hostpid 2>/dev/null' EXIT

log="$OUT/join.log"
( cd "$GD" && timeout -k 5 -s KILL 180 env \
    BOB_RUN_INIT=1 BOB_DRIVE_C="${BOB_DRIVE_C:-/home/user/sgl/TUE/BattleOfBritain/WP/drive_c}" \
    BOB_FRONTEND=1 BOB_OLE_DRAW=1 BOB_TRACE_DPLAY=1 BOB_TRACE_SESSIONS=1 \
    BOB_AUTOCLICK="${MPCLICK:-2,2}" \
    "$BOB" ) >"$log" 2>&1
bob_kill_new

fail=0
say() { printf '  %-46s %s\n' "$1" "$2"; }
n=$(grep -a "UIGetSessionListUpdate ->" "$log" | tail -1 | sed -n 's/.*-> \([0-9]*\) session.*/\1/p')
if [ -z "${n:-}" ]; then
  say "the game enumerated sessions at all" "NO -- UIGetSessionListUpdate never ran"
  say "verdict" "INCONCLUSIVE: the drive did not reach the Join path"
  echo "----------------------------------------"
  echo "INCONCLUSIVE (rc=2): nothing was measured -- fix the drive before reading either arm"
  exit 2
else
  say "the game enumerated sessions at all" "yes"
  say "sessions the JOIN list would show" "$n"
  if [ "$CONTROL" = "1" ]; then
    [ "$n" -eq 0 ] || { say "control: list is EMPTY with no host" "NO -- $n listed"; fail=1; }
  else
    [ "$n" -ge 1 ] || { say "list is POPULATED with a host up" "NO -- 0 listed"; fail=1; }
  fi
fi

echo "----------------------------------------"
if [ "$CONTROL" = "1" ]; then
  [ "$fail" -eq 0 ] && { echo "CONTROL OK: with no host the list is empty, so a populated list means something"; exit 0; }
  echo "CONTROL FAILED: the list was not empty without a host -- the assertion is not measuring the host"; exit 1
fi
[ "$fail" -eq 0 ] && { echo "PASS: the game's Join list is populated from a real host"; exit 0; }
echo "FAIL: the Join list is not populated"; exit 1
