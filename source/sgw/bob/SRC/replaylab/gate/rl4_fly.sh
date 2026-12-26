#!/usr/bin/env bash
# SPDX-License-Identifier: MPL-2.0
# This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
# distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
BIN="$1"; TAG="$2"; SECS="$3"
OUT=$HOME/ma-gates/rl4
SCR=$HOME/ma-gates/scratch
while [ "$(pgrep -c wmig)" -gt 3 ]; do sleep 1; done
cd "$SCR/rowan/mig" || exit 2
timeout -s INT -k 10 "$SECS" env SDL_VIDEODRIVER=dummy BOB_RUN_INIT=1 BOB_DRIVE_C="$SCR" MA_NO_AUDIO=1 MA_NOJOY=1 MA_NO_INTRO=1 \
  MA_QM_SWEEP=2,4 MA_AI_PILOT=9 MA_QUICKMISS=7 BOB_AUTOEXIT=${AUTOEXIT:-4000} MA_TRACE_REPLAY=1 MA_TRACE_ACMI=1 \
  BOB_CLICKSEQ="40,r1;95,r0;140,#2063@RFullPanelDial:r0.1" "$BIN" >"$OUT/$TAG.log" 2>&1
echo "exit $?" >> "$OUT/$TAG.log"
