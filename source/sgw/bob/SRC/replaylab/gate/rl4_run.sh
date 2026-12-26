#!/usr/bin/env bash
# SPDX-License-Identifier: MPL-2.0
# This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
# distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
BIN="$1"; TAG="$2"; SEQ="$3"; shift 3
OUT=$HOME/ma-gates/rl4
SCR=$HOME/ma-gates/scratch
RUNDIR=$SCR/rowan/mig
mkdir -p "$OUT"
while [ "$(pgrep -c wmig)" -gt 3 ]; do sleep 1; done
cd "$RUNDIR" || exit 2
timeout -k 5 -s KILL "${TMO:-150}" env SDL_VIDEODRIVER=offscreen BOB_RUN_INIT=1 BOB_DRIVE_C="$SCR" \
  MA_DISABLE_3D=1 MA_NO_HARDWARE=1 MA_NO_AUDIO=1 MA_NOJOY=1 MA_NO_INTRO=1 MA_TRACE_CLICK=1 MA_TRACE_RLAB=1 \
  BOB_CLICKSEQ="$SEQ" "$@" "$BIN" >"$OUT/$TAG.log" 2>&1
echo "exit $?" >> "$OUT/$TAG.log"
