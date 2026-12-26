#!/usr/bin/env bash
# SPDX-License-Identifier: MPL-2.0
# This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
# distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
. "$(dirname "${BASH_SOURCE[0]}")/bob_screen_guard.sh"
: "${BOB_PLAYER_DIR:=${BOB_GATES_DIR:-$HOME/bob-gates}/player}"; export BOB_PLAYER_DIR; mkdir -p "$BOB_PLAYER_DIR"
set -u
CAMP="${1:?campaign convoys|radar|airfields|blitz}"; SIDE="${2:?side raf|lw}"
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
BOB="${BOB:-$ROOT/build/bob}"; LOG="${3:-${OUT:-/tmp}/dayloop_${CAMP}_${SIDE}.log}"
STALL="${STALL:-240}"; TOTAL="${TOTAL:-3600}"; FF="${FF:-8}"; HIST="${HIST:-1}"
case "$CAMP" in convoys) COL=0; STOPD=12-Aug;; radar) COL=1; STOPD=24-Aug;; airfields) COL=2; STOPD=07-Sep;; blitz) COL=3; STOPD=16-Sep;; war) COL=0; STOPD=;; *) echo "bad campaign" >&2; exit 2;; esac
[ -x "$BOB" ] || { echo "no binary $BOB" >&2; exit 2; }
export SGW_OFF=1
. "$ROOT/tools/bob_use_scratch.sh"
GD="${GD:-$BOB_DRIVE_C/Program Files/Rowan Software/Battle Of Britain}"
mkdir -p "$(dirname "$LOG")"
cd "$GD" || exit 2
env SGW_OFF=1 BOB_BOTH_AUTO="${BOB_BOTH_AUTO:-1}" BOB_HIST_CAMPAIGN="$HIST" BOB_TRACE_HISTCAMP="${BOB_TRACE_HISTCAMP:-1}" BOB_TRACE_TALLY="${BOB_TRACE_TALLY:-1}" BOB_DAYLOOP=1 BOB_DAYADV="${BOB_DAYADV:-1}" BOB_CAMP_STOP="$STOPD" \
    BOB_MODAL_AUTO="${BOB_MODAL_AUTO:-400}" BOB_SIDE="$SIDE" \
    BOB_RUN_INIT=1 BOB_FRONTEND=1 BOB_OLE_DRAW=1 SDL_VIDEODRIVER=dummy \
    BOB_AUTOCLICK="1,1,#1000:$COL,1,1" BOB_MAP_ACCEPTDIR=40 BOB_MAP_ACCEPTDIR_EACHDAY="$([ "$SIDE" = lw ] && echo 1)" BOB_MAP_TIMER="$FF" "$BOB" >"$LOG" 2>&1 &
PID=$!
t0=$SECONDS; last=$SECONDS; n=0; rc=0
while kill -0 "$PID" 2>/dev/null; do
    sleep 2
    c=$(grep -ac '^\[histcamp\] day ' "$LOG")
    if [ "$c" -ne "$n" ]; then n=$c; last=$SECONDS; fi
    if grep -aq '^\[campaign-end\]' "$LOG"; then sleep 1; break; fi
    if [ $((SECONDS-last)) -gt "$STALL" ]; then echo "HANG: no new day line for ${STALL}s after $n days"; rc=3; break; fi
    if [ $((SECONDS-t0)) -gt "$TOTAL" ]; then echo "TOTAL cap ${TOTAL}s hit after $n days"; rc=4; break; fi
done
kill -INT "$PID" 2>/dev/null; sleep 3; kill -KILL "$PID" 2>/dev/null; wait "$PID" 2>/dev/null
if [ "$rc" = 0 ] && ! grep -aq '^\[campaign-end\]' "$LOG"; then
    if grep -aq 'FATAL\|=== CRASH' "$LOG"; then echo "GAME DIED (FATAL/CRASH in log)"; rc=5; else echo "game exited before the campaign ended"; rc=3; fi
fi
grep -a '^\[histcamp\] day \|^\[tally\]\|^\[campaign-end\]\|FATAL\|=== CRASH' "$LOG"
echo "days=$n rc=$rc log=$LOG"
exit $rc
