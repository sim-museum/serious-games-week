#!/usr/bin/env bash
# SPDX-License-Identifier: MPL-2.0
# This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
# distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
. "$(dirname "${BASH_SOURCE[0]}")/bob_screen_guard.sh"
: "${BOB_PLAYER_DIR:=${BOB_GATES_DIR:-$HOME/bob-gates}/player}"; export BOB_PLAYER_DIR; mkdir -p "$BOB_PLAYER_DIR"
set -u
. "$(cd "$(dirname "$0")" && pwd)/bob_safe_kill.sh"
bob_snapshot_pids
GD="${GD:-/home/user/sgl/TUE/BattleOfBritain/WP/drive_c/Program Files/Rowan Software/Battle Of Britain}"
BOB="${BOB:-/home/user/bob/build/bob}"
OUT="${OUT:-${BOB_GATES_DIR:-$HOME/bob-gates}/bob_settings_nav}"; mkdir -p "$OUT"
CLICKS="${CLICKS:-6,3,#1075,#1075,6}"
NITEMS="${NITEMS:-3}"
. "$(cd "$(dirname "$0")" && pwd)/bob_use_scratch.sh"
case "${BOB_DRIVE_C:-}" in
    */bob_scratch_*) ;;
    *) pgrep -x bob >/dev/null && { echo "REFUSING: bob already running and this run would use the player's game directory"; exit 2; } ;;
esac
( cd "$GD" && timeout -k 5 -s KILL "${TMO:-300}" env \
    BOB_RUN_INIT=1 BOB_DRIVE_C="${BOB_DRIVE_C:-/home/user/sgl/TUE/BattleOfBritain/WP/drive_c}" \
    BOB_FRONTEND=1 BOB_OLE_DRAW=1 SDL_VIDEODRIVER=dummy \
    BOB_AUTOCLICK="$CLICKS" BOB_TRACE_SETFIELD=1 BOB_TRACE_COMBO=1 \
    "$BOB" ) >"$OUT/nav.log" 2>&1
bob_kill_new
fail=0
n=$(grep -ac '\[setfield\]' "$OUT/nav.log")
echo "  settings write-backs seen: $n"
[ "$n" -gt 0 ] || { echo "  the settings screen was never committed — nothing below is meaningful — FAIL"; exit 1; }
got=$(grep -a 'setfield.*id=1075' "$OUT/nav.log" | tail -1 | sed -n 's/.*val=\([0-9-]*\).*/\1/p')
start=$(grep -a '\[combo\] SetIndex id=1075' "$OUT/nav.log" | head -1 | sed -n 's/.*<- *\([0-9-]*\).*/\1/p')
clicks=$(printf '%s' "$CLICKS" | grep -ao '#1075' | wc -l)
if [ -z "${start:-}" ]; then
    echo "  INCONCLUSIVE: no '[combo] SetIndex id=1075' line, so the START index is unknown"
    echo "  (the assertion is relative to it; without it nothing here can be judged)"
    exit 2
fi
want=$(( ( start + clicks ) % NITEMS ))
echo "  gun-camera combo (id=1075): start=$start + $clicks clicks mod $NITEMS -> expect $want, stored ${got:-none}"
[ "${got:-x}" = "$want" ] && echo "  the UI writes the preference: yes" || { echo "  MISMATCH — FAIL"; fail=1; }
u=$(grep -ac 'NOBODY ANSWERED' "$OUT/nav.log")
echo "  combo dispatches returning stack garbage: $u  (S289 hazard; must stay 0)"
[ "$u" -eq 0 ] || fail=1
echo "----------------------------------------"
[ "$fail" -eq 0 ] && echo "PASS" || { echo "FAIL"; exit 1; }
