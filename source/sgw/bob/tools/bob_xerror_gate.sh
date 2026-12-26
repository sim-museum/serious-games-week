#!/usr/bin/env bash
# SPDX-License-Identifier: MPL-2.0
# This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
# distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
set -u
HERE="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"; ROOT="${BOB_ROOT:-$(cd "$HERE/.." && pwd)}"
OUT="${1:?usage: bob_xerror_gate.sh OUTDIR}"; mkdir -p "$OUT"; OUT="$(cd "$OUT" && pwd)"
if [ -z "${BOB:-}" ]; then BOB="$ROOT/build64/bob"; [ -x "$BOB" ] || BOB="$ROOT/build/bob"; fi
[ -x "$BOB" ] || { echo "no binary at $BOB"; exit 2; }
REAL_DC="${BOB_REAL_DC:-/home/user/sgl/TUE/BattleOfBritain/WP/drive_c}"
DC="$OUT/dc"; bash "$ROOT/tools/bob_scratch_gamedir.sh" "$REAL_DC" "$DC" > "$OUT/scratch.log" 2>&1 || { echo "scratch game folder failed"; exit 2; }
GD="$DC/Program Files/Rowan Software/Battle Of Britain"
run() {
  local name=$1; shift; local RT="$OUT/$name.rt"; rm -rf "$RT" "$OUT/$name.rc"; mkdir -p "$RT" "$OUT/player"; chmod 700 "$RT"
  ( cd "$GD" && flock -w "${LOCK_WAIT:-7200}" /tmp/bob-run.lock env -u DISPLAY -u WAYLAND_DISPLAY XDG_RUNTIME_DIR="$RT" \
    timeout -k 10 -s KILL 150 gamescope --backend headless -W 1280 -H 720 -- env \
      SGW_OFF=1 BOB_HEADTRACK=0 BOB_NOJOY=1 BOB_JOY=none BOB_NOMOUSE=1 BOB_NOSOUND=1 SDL_AUDIODRIVER=dummy ALSOFT_DRIVERS=null \
      BOB_DRIVE_C="$DC" BOB_PLAYER_DIR="$OUT/player" HOME="$OUT/player" BOB_RUN_INIT=1 BOB_FRONTEND=1 BOB_OLE_DRAW=1 \
      BOB_NO_FULLSCREEN=1 BOB_GPUWARN=0 BOB_TEST_XERROR=1 "$@" \
      bash -c 'timeout -s TERM 40 "$0"; echo $? > "$1"' "$BOB" "$OUT/$name.rc" ) > "$OUT/$name.log" 2>&1
  rm -rf "$RT"
}
fail=0
run soft
rc=$(cat "$OUT/soft.rc" 2>/dev/null || echo none)
if grep -aq "\[x11\] test: the refused request did not end the game" "$OUT/soft.log" && [ "$rc" = 124 -o "$rc" = 0 ]; then
  echo "  soft: the X error was logged ($(grep -a -m1 '^\[x11\] X error' "$OUT/soft.log" | cut -c1-90)) and the game ran on (rc $rc): yes"
else echo "  soft: rc=$rc, $(grep -a -c '^\[x11\]' "$OUT/soft.log") [x11] lines -- FAIL"; fail=1; fi
run fatal BOB_X11_FATAL_ERRORS=1
rc=$(cat "$OUT/fatal.rc" 2>/dev/null || echo none)
if [ "$rc" = 1 ] && grep -aq "X Error of failed request" "$OUT/fatal.log"; then
  echo "  fatal (control, Xlib's handler): the same error ends the game with exit code 1: yes"
else echo "  fatal (control): rc=$rc -- the control did not reproduce the exit 1 (the test proves nothing) -- FAIL"; fail=1; fi
rm -rf "$DC"
[ "$fail" = 0 ] && echo "PASS: an X protocol error no longer ends the game" || { echo "FAIL"; exit 1; }
