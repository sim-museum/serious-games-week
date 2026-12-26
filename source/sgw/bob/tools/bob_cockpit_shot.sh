#!/usr/bin/env bash
# SPDX-License-Identifier: MPL-2.0
# This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
# distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
. "$(dirname "${BASH_SOURCE[0]}")/bob_screen_guard.sh"
: "${BOB_PLAYER_DIR:=${BOB_GATES_DIR:-$HOME/bob-gates}/player}"; export BOB_PLAYER_DIR; mkdir -p "$BOB_PLAYER_DIR"
export BOB_WINDOW_DISPLAY="${BOB_WINDOW_DISPLAY:-1}"
set -u
OUT="$1"; shift
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
REAL=/home/user/sgl/TUE/BattleOfBritain/WP/drive_c
SCR="${XDG_RUNTIME_DIR:-/tmp}/bob_cockpit_scratch"
[ -d "$SCR" ] || "$ROOT/tools/bob_scratch_gamedir.sh" "$REAL" "$SCR" >/dev/null
GD="$SCR/Program Files/Rowan Software/Battle Of Britain"
if pgrep -x bob >/dev/null; then echo "bob already running" >&2; exit 2; fi
( cd "$GD" && timeout -k 5 "${TMO:-60}" env BOB_DRIVE_C="$SCR" DISPLAY="${DISPLAY:-:0}" BOB_RUN_INIT=1 BOB_BOOT_FRONTEND=1 \
    BOB_QM_INDEX="${QM:-0}" BOB_QM_TIME=1 BOB_QM_WEATHER=1 BOB_DUMP_FRAME="${FRAME:-600}" BOB_DUMP_PATH="$OUT" "$@" \
    "$ROOT/build/bob" ) > "$OUT.log" 2>&1
grep -a "dumped frame" "$OUT.log" || echo "NO FRAME DUMPED (see $OUT.log)"
