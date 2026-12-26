#!/usr/bin/env bash
# SPDX-License-Identifier: MPL-2.0
# This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
# distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
. "$(dirname "${BASH_SOURCE[0]}")/bob_screen_guard.sh"
: "${BOB_PLAYER_DIR:=${BOB_GATES_DIR:-$HOME/bob-gates}/player}"; export BOB_PLAYER_DIR; mkdir -p "$BOB_PLAYER_DIR"
set -u
ROOT="/home/user/bob"
OBJ="$ROOT/build/SRC/compat/CMakeFiles/bob_compat.dir/bob_gdi_font.cpp.o"
PROBE=/tmp/bob_clip_probe
[ -f "$OBJ" ] || { echo "  no bob_gdi_font object -- build first"; exit 2; }
if [ ! -x "$PROBE" ] || [ "$ROOT/tools/clip_probe.cpp" -nt "$PROBE" ] || [ "$OBJ" -nt "$PROBE" ]; then
  g++ -m32 -fno-pie -no-pie -w -DBOB_LINUX -I "$ROOT/SRC/compat" -I "$ROOT/SRC/H" \
      "$ROOT/tools/clip_probe.cpp" "$OBJ" -o "$PROBE" || { echo "  FAIL: probe did not build"; exit 2; }
fi
echo "R21 clip gate -- text clip clips; empty rect is a no-op"
"$PROBE" 2>&1 | grep -av "face loaded"
exit ${PIPESTATUS[0]}
