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
OUT="${OUT:-$HOME/bob-gates/bob_detect}"
TMO="${TMO:-700}"
mkdir -p "$OUT"
[ -x "$BOB" ] || { echo "no binary at $BOB" >&2; exit 2; }


log="$OUT/detect.log"
echo "detection probe — German Convoys campaign, ${TMO}s"
( cd "$GD" && timeout -k 5 -s KILL "$TMO" env \
    BOB_RUN_INIT=1 BOB_FRONTEND=1 BOB_OLE_DRAW=1 SDL_VIDEODRIVER=dummy \
    BOB_AUTOCLICK="1,1,#1000:0,1,1" \
    BOB_MAP_ACCEPTDIR=40 BOB_CAMPAIGN_FLY=30 BOB_CAMPFLY_GO=1 BOB_MAP_TIMER=8 \
    BOB_TRACE_DETECT=1 BOB_TRACE_GROUNDVIS=1 BOB_TRACE_SAGWP=1 \
    BOB_SHOT=99999 BOB_SHOT_PATH="$OUT/detect.ppm" "$BOB" ) >"$log" 2>&1
bob_kill_new

echo "  ---- package census (FIRST and LAST — the picture changes) ----"
awk '/^\[detect\] CENSUS/{n++} n==1' "$log" | sed 's/^/  /'
echo "  ..."
awk '/^\[detect\] CENSUS/{last=NR} {l[NR]=$0} END{for(i=last;i<=NR;i++) if (l[i] ~ /^\[detect\]/) print l[i]}' "$log" | sed 's/^/  /'
echo "  (censuses recorded: $(grep -ac "^\[detect\] CENSUS" "$log"))"
grep -aq "^\[detect\] CENSUS" "$log" || echo "    (no census line — MoveAllSAGs never saw a live package)"
echo "  ---- detector branch histogram ----"
grep -a "^\[detect\] dispatches=" "$log" | tail -3 | sed 's/^/  /'
grep -aq "^\[detect\] dispatches=" "$log" || echo "    (no dispatches — the detection loop never ran)"
echo "  ---- the LW raid, squadron by squadron (first and last census) ----"
awk '/^\[detect\]     LWpack=/{print}' "$log" | head -8 | sed 's/^/  /'
echo "  ..."
awk '/^\[detect\]     LWpack=/{print}' "$log" | tail -8 | sed 's/^/  /'
grep -aq "^\[detect\]     LWpack=" "$log" || echo "    no LW package was ever live"
echo "  ---- LWDetectLW: the branch the LW RAID takes ----"
grep -a "^\[lwdetectlw\]" "$log" | tail -3 | sed 's/^/  /'
grep -aq "^\[lwdetectlw\]" "$log" || echo "    LWDetectLW never ran — no LW package was ever dispatched to it."
echo "  ---- GroundVisible: the RAF radar/observer network ----"
grep -a "^\[groundvis\]" "$log" | tail -4 | sed 's/^/  /'
grep -aq "^\[groundvis\]" "$log" || echo "    GroundVisible never ran."
echo "  ---- waypoint executions, by package attackmethod ----"
grep -a "^\[sagwp\] execute" "$log" | grep -o "attackmethod=[0-9]*" | sort | uniq -c | sed 's/^/    /'
echo "    total executions: $(grep -ac "^\[sagwp\] execute" "$log")"
echo "  ---- the intercept gate ----"
grep -a "^\[intercept\]" "$log" | head -8 | sed 's/^/  /'
grep -aq "^\[intercept\]" "$log" || echo "    SetRAFIntercept was NEVER CALLED in this run."
echo "  (full log: $log)"
