#!/bin/bash
# SPDX-License-Identifier: MPL-2.0
# This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
# distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
. "$(dirname "${BASH_SOURCE[0]}")/bob_screen_guard.sh"
: "${BOB_PLAYER_DIR:=${BOB_GATES_DIR:-$HOME/bob-gates}/player}"; export BOB_PLAYER_DIR; mkdir -p "$BOB_PLAYER_DIR"
set -u
ROOT=$(cd "$(dirname "$0")/.." && pwd)
DC="${DC:-$HOME/bob-test/drive_c}"; OUT="${OUT:-$HOME/bob-gates/keysweep}"; mkdir -p "$OUT"
GD="$DC/Program Files/Rowan Software/Battle Of Britain"
python3 "$ROOT/tools/bob_keysweep_gen.py" "$ROOT/doc/keymap/live_keytable_260929.txt" "$ROOT/SRC/H/KEYMAPS.H" \
        "${START_MS:-15000}" "${STEP_MS:-600}" "$OUT/dik.map" > "$OUT/dik.txt"
LAST=$(tail -n 1 "$OUT/dik.map" | cut -f1); SECS=$(( LAST / 1000 + 60 ))
echo "taps=$(wc -l < "$OUT/dik.map") last@${LAST}ms timeout=${SECS}s"
( cd "$GD" && BOB_RUN_INIT=1 BOB_DRIVE_C="$DC" BOB_BOOT_FRONTEND=1 BOB_NO_EXIT_PREFSAVE=1 BOB_DIK_MS="$(cat "$OUT/dik.txt")" \
      timeout -k 5 -s INT "$SECS" "$ROOT/build/bob" > "$OUT/run.log" 2>&1 ); rc=$?
crash=$(grep -acE '=== CRASH|Segmentation fault|SIGSEGV|Aborted' "$OUT/run.log")
taps=$(grep -ac '\[dikms\] tap' "$OUT/run.log"); last=$(grep -a '\[dikms\] tap' "$OUT/run.log" | tail -n 1)
echo "rc=$rc crash=$crash taps-fired=$taps"; echo "last: $last"
if [ -n "$last" ]; then n=$(sed -E 's/.*tap ([0-9]+) .*/\1/' <<<"$last"); sed -n "$((n+1))p" "$OUT/dik.map" | sed 's/^/last binding: /'; fi
