#!/usr/bin/env bash
# SPDX-License-Identifier: MPL-2.0
# This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
# distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
. "$(dirname "${BASH_SOURCE[0]}")/bob_screen_guard.sh"
: "${BOB_PLAYER_DIR:=${BOB_GATES_DIR:-$HOME/bob-gates}/player}"; export BOB_PLAYER_DIR; mkdir -p "$BOB_PLAYER_DIR"
set -u
ROOT="/home/user/bob"
BOB="${BOB:-$ROOT/build/bob}"
REF="${REF:-$ROOT/doc/ref/native}"
OUT="${OUT:-${BOB_GATES_DIR:-$HOME/bob-gates}/bob_parity}"
SEED="${SEED:-0}"
. "$(cd "$(dirname "$0")" && pwd)/bob_use_scratch.sh"
GD="${GD:-/home/user/sgl/TUE/BattleOfBritain/WP/drive_c/Program Files/Rowan Software/Battle Of Britain}"
mkdir -p "$OUT" "$REF"
[ -x "$BOB" ] || { echo "no binary at $BOB"; exit 2; }
E="BOB_RUN_INIT=1 BOB_FRONTEND=1 BOB_OLE_DRAW=1 SDL_VIDEODRIVER=dummy"

RECIPES="mainmenu:40:
config-gfx:70:BOB_CONFIGSCREEN=gfx
config-gfx2:70:BOB_CONFIGSCREEN=gfx2
config-control:70:BOB_CONFIGSCREEN=control
config-sound:70:BOB_CONFIGSCREEN=sound
sim-flight:70:BOB_CONFIGSCREEN=flight
sim-game:70:BOB_CONFIGSCREEN=game
sim-mission:70:BOB_CONFIGSCREEN=mission
sim-views:70:BOB_CONFIGSCREEN=views
quickshots:220:BOB_STARTFLYING=click BOB_AUTOCLICK=0
sideselect:250:BOB_AUTOCLICK=1
phaseselect:380:BOB_AUTOCLICK=1,1
entername:520:BOB_AUTOCLICK=1,1,1
bobfrag:120:BOB_BOBFRAG=1"

fail=0; missing=0; n=0; captured=0
echo "BoB screen parity -- captures vs $REF"
while IFS= read -r line; do
    [ -z "$line" ] && continue
    name="${line%%:*}"; rest="${line#*:}"; shot="${rest%%:*}"; xenv="${rest#*:}"
    n=$((n+1))
    rm -f "$OUT/$name.ppm"
    ( cd "$GD" && timeout -k 5 240 env $E $xenv BOB_SHOT="$shot" \
        BOB_SHOT_PATH="$OUT/$name.ppm" "$BOB" ) >"$OUT/$name.out" 2>&1
    if [ ! -s "$OUT/$name.ppm" ]; then
        printf '  %-16s NO CAPTURE (this run produced no image -- see %s)\n' "$name" "$OUT/$name.out"
        fail=$((fail+1)); continue
    fi
    captured=$((captured+1))
    r="$REF/$name.ppm"
    if [ ! -f "$r" ]; then
        if [ "$SEED" = "1" ]; then cp "$OUT/$name.ppm" "$r"; printf '  %-16s SEEDED reference\n' "$name"
        else printf '  %-16s NO REFERENCE (run with SEED=1 after reviewing %s)\n' "$name" "$OUT/$name.ppm"; missing=$((missing+1)); fi
        continue
    fi
    d=$(cmp -l "$OUT/$name.ppm" "$r" 2>/dev/null | wc -l)
    if [ "$d" = "0" ]; then printf '  %-16s OK byte-identical\n' "$name"
    else printf '  %-16s DIFF (%s bytes differ)\n' "$name" "$d"; fail=$((fail+1)); fi
done <<< "$RECIPES"

echo "----------------------------------------"
[ "$missing" -gt 0 ] && echo "$missing screen(s) have no reference yet -- seed them deliberately, do not auto-accept"
if [ "$captured" -ne "$n" ]; then
    echo "FAIL: only $captured of $n screen(s) were captured by this run -- the game did not render"
    exit 1
fi
if [ "$fail" -eq 0 ] && [ "$missing" -eq 0 ]; then echo "PASS: $n screen(s) byte-identical ($captured captured this run)"; exit 0; fi
[ "$fail" -eq 0 ] && exit 2
echo "FAIL: a screen differs from its reference (captures in $OUT)"; exit 1
