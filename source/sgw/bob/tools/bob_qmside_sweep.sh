#!/usr/bin/env bash
# SPDX-License-Identifier: MPL-2.0
# This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
# distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
. "$(dirname "${BASH_SOURCE[0]}")/bob_screen_guard.sh"
: "${BOB_PLAYER_DIR:=${BOB_GATES_DIR:-$HOME/bob-gates}/player}"; export BOB_PLAYER_DIR; mkdir -p "$BOB_PLAYER_DIR"
set -u
while pgrep -x bob >/dev/null; do sleep 15; done
ROOT=/home/user/bob; OUT=$HOME/bob-gates/qmside; mkdir -p $OUT
export BOB_SCRATCH_DIR=/tmp/bob_scratch_qm_$$
. "$ROOT/tools/bob_use_scratch.sh"
for k in 0 1 2 3 4 5 6 7; do
  seq="0"; for ((i=0;i<k;i++)); do seq="$seq,#2056"; done; seq="$seq,#1057:2,#2144"
  ( cd "$GD" && timeout -k 5 -s KILL 150 env SDL_VIDEODRIVER=dummy BOB_RUN_INIT=1 BOB_FRONTEND=1 BOB_OLE_DRAW=1 BOB_TRACE_OLE=1 BOB_TRACE_CLICK=1 BOB_TRACE_QS=1 \
      BOB_AUTOCLICK="$seq" BOB_QM_HARNESS=1 "$ROOT/build/bob" ) > "$OUT/sweep_$k.log" 2>&1
  fam=$(grep -a '\[qs\] family index=' $OUT/sweep_$k.log | tail -1 | cut -c1-80)
  names=$(grep -a '\[qs\] family\[' $OUT/sweep_$k.log | head -12 | sed 's/.*= quickmissions\[[0-9]*\] //' | tr '\n' '|')
  flag=$(grep -a '\[qs\] piloted flag clicked' $OUT/sweep_$k.log | tail -1 | cut -c1-120)
  echo "k=$k  ${fam:-<no family event>}  flag: ${flag:-<NOT CLICKED>}"
  [ $k = 0 ] && echo "families: $names"
  tot=$(grep -a '\[qs\] .* families total' $OUT/sweep_$k.log | head -1 | sed 's/.*\] \([0-9]*\) families.*/\1/')
  [ -n "${tot:-}" ] && [ $((k+1)) -ge "$tot" ] && break
done
echo QMSIDE-SWEEP-done
