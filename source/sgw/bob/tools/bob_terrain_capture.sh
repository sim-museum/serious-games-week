#!/usr/bin/env bash
# SPDX-License-Identifier: MPL-2.0
# This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
# distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
. "$(dirname "${BASH_SOURCE[0]}")/bob_screen_guard.sh"
: "${BOB_PLAYER_DIR:=${BOB_GATES_DIR:-$HOME/bob-gates}/player}"; export BOB_PLAYER_DIR; mkdir -p "$BOB_PLAYER_DIR"
set -u
OUT="${1:?usage: bob_terrain_capture.sh <outdir> <name> [env...]}"; NAME="${2:?name}"; shift 2
mkdir -p "$OUT"; OUT="$(cd "$OUT" && pwd)"
. "$(cd "$(dirname "$0")" && pwd)/bob_use_scratch.sh"
BOB="${BOB:-$(cd "$(dirname "$0")/.." && pwd)/build/bob}"
cd "$GD" || exit 2
timeout -k 5 -s KILL "${TMO:-90}" env DISPLAY="${DISPLAY:-:0}" BOB_RUN_INIT=1 BOB_DRIVE_C="$BOB_DRIVE_C" \
  BOB_BOOT_FRONTEND=1 BOB_QM_INDEX="${QM:-1}" BOB_QM_WEATHER=0 BOB_NOCLOUDS=1 BOB_TRACE_HUD=1 BOB_TRACE_PERSP=20 \
  BOB_SDL_KEY_MS_LAUNCHREL=1 BOB_SDL_KEY_MS="6000,1073741887,150;9000,112,150;14000,1073741916,120" \
  BOB_DUMP_AFTER_KEY=400 BOB_DUMP_FRAME_COUNT=200 BOB_EXIT_AFTER_DUMP=1 BOB_DUMP_PATH="$OUT/$NAME.ppm" \
  "$@" "$BOB" > "$OUT/$NAME.log" 2>&1
rc=$?
n=$(ls "$OUT/$NAME".ppm.[0-9][0-9][0-9].ppm 2>/dev/null | wc -l)
echo "  $NAME: exit=$rc, $n frames dumped, last HUD: $(grep -a '^\[hud\]' "$OUT/$NAME.log" | tail -1)"
[ "$n" -gt 0 ]
