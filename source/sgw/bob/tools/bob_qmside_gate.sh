#!/usr/bin/env bash
# SPDX-License-Identifier: MPL-2.0
# This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
# distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
. "$(dirname "${BASH_SOURCE[0]}")/bob_screen_guard.sh"
: "${BOB_PLAYER_DIR:=${BOB_GATES_DIR:-$HOME/bob-gates}/player}"; export BOB_PLAYER_DIR; mkdir -p "$BOB_PLAYER_DIR"
set -u
ROOT=/home/user/bob; OUT=$HOME/bob-gates/qmside
export BOB_SCRATCH_DIR=/tmp/bob_scratch_qm_$$
. "$ROOT/tools/bob_use_scratch.sh"
( cd "$GD" && timeout -k 5 -s KILL 150 env SDL_VIDEODRIVER=dummy \
    BOB_RUN_INIT=1 BOB_FRONTEND=1 BOB_OLE_DRAW=1 BOB_TRACE_OLE=1 BOB_TRACE_CLICK=1 \
    BOB_AUTOCLICK="0,#2056,#2056,#1057:2,#2144" \
    BOB_DUMP_GDI=1 BOB_QM_HARNESS=1 "$ROOT/build/bob" ) > "$OUT/qmside.log" 2>&1
echo "EXIT=$?"
