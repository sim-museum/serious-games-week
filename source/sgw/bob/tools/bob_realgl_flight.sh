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
OUT="${1:-${OUT:-$HOME/bob-gates/bob_realgl_flight}}"
TMO="${TMO:-600}"
EVERY="${EVERY:-600}"
mkdir -p "$OUT"
[ -x "$BOB" ] || { echo "no binary at $BOB" >&2; exit 2; }
if pgrep -x bob >/dev/null 2>&1; then
  echo "  REFUSING TO RUN: bob is already running (pid $(pgrep -x bob | tr '\n' ' '))." >&2; exit 2
fi

log="$OUT/flight.log"
echo "real-GL campaign flight — German Convoys, ${TMO}s, dumping every ${EVERY}th 3D frame"
( cd "$GD" && timeout -k 5 -s KILL "$TMO" env \
    DISPLAY="${DISPLAY:-:0}" \
    BOB_RUN_INIT=1 BOB_FRONTEND=1 BOB_OLE_DRAW=1 \
    BOB_AUTOCLICK="1,1,#1000:0,1,1" \
    BOB_MAP_ACCEPTDIR=40 BOB_CAMPAIGN_FLY=30 BOB_CAMPFLY_GO=1 BOB_MAP_TIMER=8 \
    BOB_TRACE_HUD=1 BOB_SHOT3D_EVERY="$EVERY" BOB_SHOT3D_PATH="$OUT/f" \
    "$BOB" ) >"$log" 2>&1
bob_kill_new

n=$(ls "$OUT"/f.*.ppm 2>/dev/null | wc -l)
echo "  3D frames dumped: $n"
nhud=$(grep -ac "^\[hud\]" "$log")
echo "  HUD samples: $nhud"
if [ "$nhud" -gt 0 ]; then
  echo "  first: $(grep -a '^\[hud\]' "$log" | head -1)"
  echo "  peak : $(grep -a '^\[hud\]' "$log" | sed 's/.*alt=\([0-9-]*\).*/\1 &/' | sort -rn | head -1 | cut -d' ' -f2-)"
  echo "  last : $(grep -a '^\[hud\]' "$log" | tail -1)"
else
  echo "  NO HUD SAMPLES — the flight never reached the 3D overlay, so nothing below is meaningful"
fi
[ "$n" -gt 0 ] || { echo "  NO FRAMES — nothing to score (see $log)"; exit 1; }
