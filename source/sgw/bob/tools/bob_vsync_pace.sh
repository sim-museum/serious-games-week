#!/usr/bin/env bash
# SPDX-License-Identifier: MPL-2.0
# This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
# distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
. "$(dirname "${BASH_SOURCE[0]}")/bob_screen_guard.sh"
: "${BOB_PLAYER_DIR:=${BOB_GATES_DIR:-$HOME/bob-gates}/player}"; export BOB_PLAYER_DIR; mkdir -p "$BOB_PLAYER_DIR"
set -u
. "$(cd "$(dirname "$0")" && pwd)/bob_use_scratch.sh"
BOB=${BOB:-/home/user/bob/build/bob}
OUT=${OUT:-${BOB_GATES_DIR:-$HOME/bob-gates}/bob_vsync_pace}; mkdir -p "$OUT"
SECS=${SECS:-42}; QM=${QM:-11}

arm() {
  ( cd "$GD" && timeout -k 5 -s KILL "$SECS" env DISPLAY="${DISPLAY:?no display: run under tools/bob_gates_headless.sh}" BOB_RUN_INIT=1 \
      BOB_DRIVE_C="$BOB_DRIVE_C" BOB_BOOT_FRONTEND=1 BOB_QM_INDEX=$QM \
      BOB_AUTOFLY=padlock BOB_TRACE_FRAMETIME=1 $2 "$BOB" ) > "$OUT/$1.log" 2>&1
  FPS=$(grep -a "=> .* fps" "$OUT/$1.log" | tail -1 | sed -n 's/.*=> \([0-9.]*\) fps.*/\1/p')
  IVAL=$(grep -a "swap interval ->" "$OUT/$1.log" | tail -1)
  PACED=$(grep -ac "pacing frames in software" "$OUT/$1.log")
  echo "  $1: fps=${FPS:-<none>} paced=$PACED"
  echo "      ${IVAL:-<no swap-interval line>}"
  [ -z "${FPS:-}" ] && { echo "  INCONCLUSIVE: no frametime report in the $1 arm -- it never flew"; exit 2; }
}

echo "vsync / frame-pacing gate (PO: dogfight flicker), ${SECS}s per arm"
arm control "BOB_VSYNC=0 BOB_NO_FPSCAP=1"; CFPS=$FPS; CPACED=$PACED
arm paced   "BOB_VSYNC=0";                 PFPS=$FPS; PPACED=$PACED
arm default "";                            DFPS=$FPS; DPACED=$PACED; DIVAL="$IVAL"
echo "----------------------------------------"
ok=1
if [ "$(echo "${CFPS:-0} > 150" | bc -l)" != "1" ]; then
  echo "FAIL/RETHINK: the control ran at ${CFPS} fps, not the runaway rate the defect needs."
  echo "              Without a reproduced defect this gate cannot show the fix does anything."; ok=0
elif [ "$CPACED" != "0" ]; then
  echo "FAIL: the control paced (BOB_NO_FPSCAP=1 must disable pacing entirely)"; ok=0
else
  echo "PASS  control reproduces it: ${CFPS} fps with no vsync and pacing off"
fi
if [ "$(echo "${PFPS:-999} > 75" | bc -l)" = "1" ]; then
  echo "FAIL: with pacing on, still ${PFPS} fps -- not held to the refresh"; ok=0
elif [ "$PPACED" -lt 1 ]; then
  echo "FAIL: pacing never engaged despite no vsync"; ok=0
else
  echo "PASS  pacing holds it to ${PFPS} fps (control ${CFPS})"
fi
if echo "$DIVAL" | grep -q "> 1 (vsync)"; then
  if [ "$DPACED" != "0" ]; then
    echo "FAIL: pacing engaged even though the driver granted vsync"; ok=0
  else
    echo "PASS  inert under real vsync: interval 1, no pacing, ${DFPS} fps"
  fi
else
  echo "  NOTE: this driver did not grant interval 1, so the inert-under-vsync arm is untested here."
  echo "        ($DIVAL)"
fi
[ "$ok" = 1 ] && echo "VSYNC/PACING GATE: PASS" || { echo "VSYNC/PACING GATE: FAIL"; exit 1; }
