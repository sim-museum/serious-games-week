#!/bin/bash
# SPDX-License-Identifier: MPL-2.0
# This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
# distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
. "$(dirname "${BASH_SOURCE[0]}")/bob_screen_guard.sh"
: "${BOB_PLAYER_DIR:=${BOB_GATES_DIR:-$HOME/bob-gates}/player}"; export BOB_PLAYER_DIR; mkdir -p "$BOB_PLAYER_DIR"
set -u
ROOT=/home/user/bob
OUT=$HOME/bob-gates/r20/s9qm; mkdir -p "$OUT"; rm -f "$OUT"/q.*
export BOB_SCRATCH_DIR=/tmp/bob_scratch_qm_$$
. "$ROOT/tools/bob_use_scratch.sh"
( cd "$GD" && timeout -k 5 -s INT 75 env DISPLAY="${DISPLAY:?no display: run under tools/bob_gates_headless.sh}" BOB_RUN_INIT=1 BOB_BOOT_FRONTEND=1 BOB_TRACE_TABLEFOG=1 \
    BOB_TABLEFOG_AB=1 BOB_SHOT3D_EVERY=1200 BOB_SHOT3D_PATH="$OUT/q" "$ROOT/build/bob" ) > "$OUT/qm.log" 2>&1
echo "EXIT=$?"
