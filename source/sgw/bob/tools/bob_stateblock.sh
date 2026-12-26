#!/usr/bin/env bash
# SPDX-License-Identifier: MPL-2.0
# This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
# distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
. "$(dirname "${BASH_SOURCE[0]}")/bob_screen_guard.sh"
: "${BOB_PLAYER_DIR:=${BOB_GATES_DIR:-$HOME/bob-gates}/player}"; export BOB_PLAYER_DIR; mkdir -p "$BOB_PLAYER_DIR"
set -u
ROOT=/home/user/bob
OUT=$HOME/bob-gates/r20
rm -f "$OUT"/padlock/pres*.ppm
mkdir -p "$OUT/sb_${SB_TAG:-trace}" "$OUT/padlock"
export BOB_SCRATCH_DIR=/tmp/bob_scratch_f12_$$
. "$ROOT/tools/bob_use_scratch.sh"
( cd "$GD" && timeout -k 5 -s KILL 600 env DISPLAY="${DISPLAY:?no display: run under tools/bob_gates_headless.sh}" \
    BOB_RUN_INIT=1 BOB_FRONTEND=1 BOB_OLE_DRAW=1 \
    BOB_AUTOCLICK="1,1,#1000:0,1,1" BOB_MAP_ACCEPTDIR=40 \
    BOB_CAMPAIGN_FLY=90 BOB_CAMPFLY_GO=1 BOB_MAP_TIMER=8 BOB_TRACE_CAMPFLY=1 \
    BOB_SDL_KEY_MS="150000,1073741893,200" BOB_AUTOFLY=view1c BOB_TRACE_STATEBLOCKS=1 ${SB_EXTRA:-} BOB_SHOT3D_EVERY=300 BOB_SHOT3D_PATH=$HOME/bob-gates/r20/sb_${SB_TAG:-trace}/f BOB_SDL_KEY_MS_LAUNCHREL=1 \
    BOB_SHOT2D_EVERY=1 BOB_SHOT2D_AFTER3D=1 BOB_SHOT2D_PATH="$OUT/padlock/pres" \
    BOB_DUMP_GDI=1 BOB_R20_HARNESS=1 "$ROOT/build/bob" ) > "$OUT/sb_${SB_TAG:-trace}.log" 2>&1
echo "EXIT=$?"
ls -la "$OUT"/padlock | tail -5
