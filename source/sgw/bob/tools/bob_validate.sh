#!/usr/bin/env bash
# SPDX-License-Identifier: MPL-2.0
# This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
# distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
. "$(dirname "${BASH_SOURCE[0]}")/bob_screen_guard.sh"
: "${BOB_PLAYER_DIR:=${BOB_GATES_DIR:-$HOME/bob-gates}/player}"; export BOB_PLAYER_DIR; mkdir -p "$BOB_PLAYER_DIR"
export BOB_WINDOW_DISPLAY="${BOB_WINDOW_DISPLAY:-1}"
set -u

TAG="${1:-shot}"
LANDFIX="${2:-0}"
FRAME="${3:-120}"

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
DRIVE_C="${BOB_DRIVE_C:-$HOME/sgl/TUE/BattleOfBritain/WP/drive_c}"
GAME_DIR="$DRIVE_C/Program Files/Rowan Software/Battle Of Britain"
BOB="${BOB_BIN:-$SCRIPT_DIR/../build/bob}"
OUT=$HOME/bob-gates/bobval
mkdir -p "$OUT"

CAM_X="${CAM_X:-25677824}"
CAM_Y="${CAM_Y:-300000}"
CAM_Z="${CAM_Z:-35008512}"
CAM_PITCH="${CAM_PITCH:--6000}"
CAM_HDG="${CAM_HDG:-0}"
CAM_ROLL="${CAM_ROLL:-0}"
QM_INDEX="${QM_INDEX:-0}"

rm -f "$OUT/bobframe.ppm"
( cd "$GAME_DIR" && timeout 25 env \
    DISPLAY="${DISPLAY:?no display: run under tools/bob_gates_headless.sh}" \
    BOB_DRIVE_C="$DRIVE_C" \
    BOB_RUN_INIT=1 BOB_BOOT_FRONTEND=1 \
    BOB_QM_INDEX="$QM_INDEX" \
    BOB_LANDFIX="$LANDFIX" \
    BOB_CAM_X="$CAM_X" BOB_CAM_Y="$CAM_Y" BOB_CAM_Z="$CAM_Z" \
    BOB_CAM_PITCH="$CAM_PITCH" BOB_CAM_HDG="$CAM_HDG" BOB_CAM_ROLL="$CAM_ROLL" \
    BOB_DUMP_FRAME="$FRAME" BOB_EXIT_AFTER_DUMP=1 \
    BOB_DUMP_PATH="$OUT/bobframe.ppm" \
    "$BOB" >"$OUT/$TAG.log" 2>&1 )

echo "=== $TAG (landfix=$LANDFIX frame=$FRAME cam=($CAM_X,$CAM_Y,$CAM_Z) pitch=$CAM_PITCH hdg=$CAM_HDG) ==="
grep -aE '\[present\] dumped|FATAL|assert' "$OUT/$TAG.log" | head -3

if [ ! -s "$OUT/bobframe.ppm" ]; then
    echo "  NO FRAME captured (see "$OUT/$TAG.log")"
    exit 1
fi

python3 - "$OUT/$TAG.png" "$OUT/bobframe.ppm" <<'PY'
import sys
from PIL import Image
im = Image.open(sys.argv[2]).convert('RGB')
im.save(sys.argv[1])
w,h = im.size
px = list(im.getdata())
colors = set(px)
print(f"  size={w}x{h}  distinct_colours={len(colors)}")
# coarse top/middle/bottom band sampling — terrain should differ from sky
def band(y0,y1):
    s=[px[y*w+x] for y in range(y0,y1) for x in range(0,w,17)]
    cs=set(s)
    avg=tuple(sum(c[i] for c in s)//len(s) for i in range(3))
    return avg,len(cs)
for name,(y0,y1) in [("top",(0,h//3)),("mid",(h//3,2*h//3)),("bot",(2*h//3,h))]:
    avg,nc = band(y0,y1)
    print(f"  {name}: avg_rgb={avg} distinct={nc}")
print(f"  saved {sys.argv[1]}")
PY