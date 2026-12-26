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
OUT="${OUT:-${BOB_GATES_DIR:-$HOME/bob-gates}/bob_convoy_gate}"
TMO="${TMO:-600}"
CONTROL="${CONTROL:-0}"
ACCEPT="BOB_MAP_ACCEPTDIR=40"
[ "$CONTROL" = "1" ] && ACCEPT=""
mkdir -p "$OUT"
[ -x "$BOB" ] || { echo "no binary at $BOB" >&2; exit 2; }

log="$OUT/convoy.log"
echo "German (Luftwaffe) Convoys campaign — end to end"
( cd "$GD" && timeout -k 5 -s KILL "$TMO" env \
    BOB_RUN_INIT=1 BOB_FRONTEND=1 BOB_OLE_DRAW=1 SDL_VIDEODRIVER=dummy \
    BOB_AUTOCLICK="1,1,#1000:0,1,1" \
    $ACCEPT BOB_CAMPAIGN_FLY=30 BOB_CAMPFLY_GO=1 BOB_MAP_TIMER=8 \
    BOB_TRACE_CAMPFLY=1 BOB_TRACE_LWDIR=1 \
    BOB_TRACE_SKIP=1 \
    BOB_SHOT=99999 BOB_SHOT_PATH="$OUT/convoy.ppm" "$BOB" ) >"$log" 2>&1
bob_kill_new

fail=0
say() { printf '  %-42s %s\n' "$1" "$2"; }
chk() { if grep -aq "$2" "$log"; then say "$1" "yes"; else say "$1" "NO — FAIL"; fail=1; fi; }

chk "Luftwaffe side selected"        "localplayer=2(LW)"
chk "Convoys phase (index 0)"        "\[campphase\] whichcamp=0"
chk "Directives opened for the LW"   "OpenDirectivetoggle(NULL)"
chk "directives accepted"            "\[directives\] accept"
chk "a raid package was selected"    "hipack=[0-9]"
chk "a LIVE squadron was chosen"     "playersquadron=[0-9]"
chk "briefing raised"                "LaunchFullPane(bobfrag"
brief=$(grep -a "^\[skip\] dlgId=1164" "$log" | tail -1)
if [ -n "$brief" ]; then
    echo "  briefing (IDD_BOBFRAG) draw profile:"
    echo "    ${brief#*| }"
    grep -a "^\[skipid\] dlgId=1164" "$log" | sed 's/^/    /'
else
    echo "  briefing draw profile:                     NOT TRACED (the drawer never ran for it)"
fi
chk "Fly reached 3D"                 "InThe3D=1"
if grep -aq "FATAL" "$log"; then say "no fatal error" "FATAL present — FAIL"; fail=1; else say "no fatal error" "yes"; fi

echo "----------------------------------------"
if [ "$CONTROL" = "1" ]; then
  if [ "$fail" -ne 0 ]; then
    echo "CONTROL OK: with the LW orders never accepted, the campaign has nothing to fly and this"
    echo "            gate fails -- so it is discriminating, not just passing."
    exit 0
  else
    echo "CONTROL BROKEN: passed even with the orders never accepted. This gate does not test what"
    echo "                it claims; see the header."
    exit 1
  fi
fi
if [ "$fail" -eq 0 ]; then
  echo "PASS: the German Convoys campaign reaches 3D (log $log)"
else
  echo "FAIL"; exit 1
fi
