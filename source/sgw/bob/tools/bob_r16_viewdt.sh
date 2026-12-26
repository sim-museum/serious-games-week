#!/usr/bin/env bash
# SPDX-License-Identifier: MPL-2.0
# This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
# distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
. "$(dirname "${BASH_SOURCE[0]}")/bob_screen_guard.sh"
: "${BOB_PLAYER_DIR:=${BOB_GATES_DIR:-$HOME/bob-gates}/player}"; export BOB_PLAYER_DIR; mkdir -p "$BOB_PLAYER_DIR"
set -u
. "$(cd "$(dirname "$0")" && pwd)/bob_use_scratch.sh"
GD="${GD:-/home/user/sgl/TUE/BattleOfBritain/WP/drive_c/Program Files/Rowan Software/Battle Of Britain}"
BOB=${BOB:-/home/user/bob/build/bob}; OUT=${BOB_GATES_DIR:-$HOME/bob-gates}/bob_r16; mkdir -p "$OUT"; SECS=${SECS:-150}
arm() {
  ( cd "$GD" && timeout -k 5 -s KILL "$SECS" env BOB_RUN_INIT=1 BOB_DRIVE_C="$BOB_DRIVE_C" \
      BOB_BOOT_FRONTEND=1 BOB_AUTOFLY=padlock BOB_TRACE_VIEWDT=1 $2 "$BOB" ) > "$OUT/$1.log" 2>&1
  local last; last=$(grep -a "^\[viewdt\] n=" "$OUT/$1.log" | tail -1)
  local tap; tap=$(grep -ac "PADLOCKTOG tapped" "$OUT/$1.log")
  echo "  $1: padlock tapped=$tap"; echo "  $1: ${last:-<no viewdt report>}"
  [ -z "$last" ] && { echo "  INCONCLUSIVE: no view_dt samples in the $1 arm -- the flight never rendered"; exit 2; }
  [ "$tap" -ge 1 ] || { echo "  INCONCLUSIVE: PADLOCKTOG never fired in the $1 arm"; exit 2; }
  MAX=$(echo "$last" | sed -n 's/.*max=\([0-9]*\).*/\1/p'); RESETS=$(echo "$last" | sed -n 's/.*resets=\([0-9]*\).*/\1/p')
  N=$(echo "$last" | sed -n 's/^\[viewdt\] n=\([0-9]*\).*/\1/p')
}
echo "R16-S5 -- view_dt sawtooth, ${SECS}s per arm"
arm off "BOB_NO_MOVESTAMP=1 BOB_TIMER_SLICES=1"; OFFMAX=$MAX; OFFRES=$RESETS
arm on  ""; ONMAX=$MAX; ONRES=$RESETS; ONN=$N
echo "----------------------------------------"
if [ "${OFFMAX:-0}" -lt 300 ] || [ "${OFFRES:-0}" -lt 1 ]; then
  echo "FAIL/RETHINK: the control did NOT sawtooth (max=$OFFMAX resets=$OFFRES) -- the premise is wrong"
  echo "              (the control reverts BOTH R16 and R18; if it is quiet, something else now"
  echo "               bounds view_dt and this gate is testing a defect that can no longer occur)"; exit 1; fi
if [ "${ONMAX:-999}" -ge 60 ]; then
  echo "FAIL: with the stamp in, view_dt still reaches ${ONMAX} ms (one move period is 40)"; exit 1; fi
if [ $(( ONRES * 100 )) -gt $(( ONN * 2 )) ]; then
  echo "FAIL: ${ONRES} negative/clamp resets in ${ONN} frames -- move_time_ms has two writers"; exit 1; fi
echo "PASS: control drifts to ${OFFMAX} ms (${OFFRES} snaps); with the clock stamp view_dt peaks at ${ONMAX} ms, resets ${ONRES}/${ONN}"
