#!/bin/bash
# SPDX-License-Identifier: MPL-2.0
# This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
# distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
. "$(dirname "${BASH_SOURCE[0]}")/bob_screen_guard.sh"
export SGW_OFF=1
. /home/user/bob/tools/bob_use_scratch.sh
T=$1
OUT=/home/user/bob-gates/rl2/$T; mkdir -p "$OUT"
( cd "$GD" && timeout -k 10 -s INT ${SECS:-60} env DISPLAY="${DISPLAY:?no display: run under tools/bob_gates_headless.sh}" BOB_RUN_INIT=1 BOB_DRIVE_C="$BOB_DRIVE_C" \
    BOB_BOOT_FRONTEND=1 BOB_QM_INDEX=${QM:-12} BOB_TRACE_VID=1 \
    BOB_SDL_KEY_MS="${KEYS:-8000,1073741893,300}" BOB_SDL_KEY_MS_LAUNCHREL=1 \
    BOB_SHOT3D_EVERY=${SHOTEVERY:-60} BOB_SHOT3D_PATH="$OUT/f" \
    ${MOUSE:+BOB_TEST_MOUSE=$MOUSE} ${WINPOS:+BOB_WINPOS=$WINPOS} ${RES:+BOB_FORCE_RES=$RES} \
    ${BIN:-/home/user/bob/build64/bob} ) > "$OUT/run.log" 2>&1
echo EXIT=$?
